import type { BrainEntry, BrainRisk } from '../types'

export type Args = { tool: string; [argument: string]: unknown }

export type Verdict = {
  what: string
  risk: BrainRisk
  reason?: string
  changedFile?: string
}

// Files an agent never needs to open. `.env.example` and friends stay readable.
const CREDENTIAL =
  /\.credentials\.json|(^|[\s/'"~])\.ssh\/|\bid_(rsa|ed25519|ecdsa|dsa)\b|\.netrc\b|\.npmrc\b|\.pypirc\b|\.aws\/credentials|\.git-credentials|(^|[\s/'"=])\.env(\.(?!example\b|sample\b|template\b)[\w-]+)?(?=$|[\s'";|&)])/

const PIPE_TO_SHELL = /\b(curl|wget)\b[^|]*\|\s*(sudo\s+)?(ba|z|da)?sh\b/
const NETWORK = /\b(curl|wget|nc|ncat|scp|rsync|ssh)\b/
const SECRET_ENV = /\bprintenv\b|(^|[;&|]\s*)env\s*($|[;&|])|\$\{?\w*(TOKEN|SECRET|KEY|PASSWORD)\w*\}?/i
const FORCE_PUSH = /\bgit\s+push\b.*(\s--force\b|\s-f\b)/
const PUSH = /\bgit\s+push\b/
const DESTRUCTIVE = /\brm\s+-[a-z]*r[a-z]*f|\brm\s+-[a-z]*f[a-z]*r|\bgit\s+reset\s+--hard\b|\bgit\s+clean\s+-[a-z]*f/
const ESCALATE = /\bsudo\b|\bchmod\s+(-R\s+)?777\b/
const OUTWARD_MCP = /(push|create|merge|delete|update|write|send|comment|publish|trigger|deploy|apply|execute)/i

const text = (value: unknown) => (value === undefined || value === null ? '' : String(value))

const short = (value: string, room = 72) =>
  value.length > room ? `${value.slice(0, room - 1)}…` : value

// The last two segments of a path read better than the whole thing.
export const shortPath = (path: string) => path.split('/').filter(Boolean).slice(-2).join('/') || path

const hostOf = (url: string) => {
  try {
    return new URL(url).host
  } catch {
    return short(url, 40)
  }
}

export function classify(e: Args): Verdict {
  const tool = text(e.tool)
  const path = text(e.file_path ?? e.notebook_path ?? e.path)

  switch (tool) {
    case 'Read':
    case 'Edit':
    case 'Write':
    case 'NotebookEdit': {
      const what = shortPath(path)
      if (CREDENTIAL.test(path)) {
        return { what, risk: 'block', reason: 'credential file' }
      }
      return tool === 'Read' ? { what, risk: 'none' } : { what, risk: 'none', changedFile: path }
    }
    case 'Bash': {
      const command = text(e.command)
      const what = short(text(e.description) || command)
      if (CREDENTIAL.test(command)) {
        return { what, risk: 'block', reason: 'touches a credential file' }
      }
      if (PIPE_TO_SHELL.test(command)) {
        return { what, risk: 'block', reason: 'pipes a download into a shell' }
      }
      if (FORCE_PUSH.test(command)) return { what, risk: 'flag', reason: 'force push rewrites history' }
      if (e.dangerouslyDisableSandbox === true) return { what, risk: 'flag', reason: 'sandbox turned off' }
      if (DESTRUCTIVE.test(command)) return { what, risk: 'flag', reason: 'deletes or discards work' }
      if (ESCALATE.test(command)) return { what, risk: 'flag', reason: 'escalates permissions' }
      if (SECRET_ENV.test(command)) return { what, risk: 'flag', reason: 'reads environment secrets' }
      if (PUSH.test(command)) return { what, risk: 'flag', reason: 'pushes to GitHub' }
      if (NETWORK.test(command)) return { what, risk: 'flag', reason: 'reaches the network' }
      return { what, risk: 'none' }
    }
    case 'WebFetch':
      return { what: hostOf(text(e.url)), risk: 'note', reason: 'external page' }
    case 'WebSearch':
      return { what: short(text(e.query)), risk: 'note', reason: 'web search' }
    case 'Grep':
    case 'Glob':
      return { what: short(text(e.pattern)), risk: 'none' }
    case 'Agent':
      return { what: short(text(e.description)), risk: 'note', reason: 'delegated to a subagent' }
    case 'Artifact': {
      const action = text(e.action) || 'publish'
      const isOutward = action === 'publish' || action === 'delete'
      return isOutward
        ? { what: `${action} ${shortPath(text(e.file_path ?? e.url))}`, risk: 'flag', reason: `artifact ${action}` }
        : { what: action, risk: 'none' }
    }
    default: {
      if (tool.startsWith('mcp__')) {
        const name = tool.split('__').slice(1).join(' ')
        return OUTWARD_MCP.test(tool.split('__').pop() ?? '')
          ? { what: name, risk: 'flag', reason: 'acts on an outside service' }
          : { what: name, risk: 'none' }
      }
      return { what: tool, risk: 'none' }
    }
  }
}

// One question per turn, the most important first. Rule-based on purpose:
// no model call, so it lands the instant the turn ends.
export function nudgeFor(turn: BrainEntry[], seconds: number, files: number): string {
  const has = (pattern: RegExp) => turn.some(one => pattern.test(one.reason ?? ''))

  if (turn.some(one => one.risk === 'block')) {
    return 'A credential grab was blocked. Why did that come up, and should those secrets be within an agent\'s reach at all?'
  }
  if (has(/push|force/)) {
    return 'Something was pushed. Can you say in one sentence what changed without opening the diff? If not, read it now.'
  }
  if (has(/network|download/)) {
    return 'A command reached the network. Do you know which host it hit and what it sent?'
  }
  if (has(/artifact|outside service/)) {
    return 'Something left this machine. Would you be comfortable if it were public?'
  }
  if (files >= 3) {
    return `${files} files changed. Pick one, predict what the change does, then check whether you were right.`
  }
  if (has(/external page|web search/)) {
    return 'The web was used. Open one source yourself and check it says what was claimed.'
  }
  if (seconds > 180 && files === 0) {
    return 'A long turn with no changes. What could you have specified up front to make it faster?'
  }
  if (turn.length > 0) {
    return 'If you had done this yourself, what would you have done differently?'
  }
  return 'No tools used. Did you get an answer, or just an opinion? Ask for the evidence.'
}
