import { atom, read, update } from 'claude-code'
import type { EngineInterface, Register } from 'claude-code'

import type { BrainEntry, BrainTurn } from '../types'
import { classify, nudgeFor, shortPath } from './rules'
import type { Args } from './rules'

const PANE = 'second-brain'
const TITLE = 'Second brain'
const KEEP = 300

const log = atom({ plugin: 'second-brain', key: 'log' } as const, [])
const files = atom({ plugin: 'second-brain', key: 'files' } as const, [])
const turn = atom({ plugin: 'second-brain', key: 'turn' } as const, null)
const turnFrom = atom({ plugin: 'second-brain', key: 'turnFrom' } as const, 0)
const isBandHidden = atom({ plugin: 'second-brain', key: 'isBandHidden' } as const, false)

const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? '' : 's'}`

async function record($: EngineInterface, entry: BrainEntry) {
  await update($, log, list => [...list, entry].slice(-KEEP))
}

async function refreshStatus($: EngineInterface) {
  const list = await read($, log)
  const flags = list.filter(one => one.risk === 'flag').length
  const blocked = list.filter(one => one.risk === 'block').length
  const alarm = blocked > 0 ? ` · ${blocked} blocked` : ''
  $.ui.status(`🧠 ${plural(list.length, 'call')} · ${plural(flags, 'flag')}${alarm}`)
}

async function clear($: EngineInterface) {
  await update($, log, () => [])
  await update($, files, () => [])
  await update($, turn, () => null)
  await refreshStatus($)
}

export const register: Register = on => {
  let seq = 0
  let startedAt = 0

  on('session.start', async ($, e, next) => {
    await $.command.register({
      name: 'brain',
      description: 'Open the second-brain pane: what Claude did, what was risky, what to think about',
    })
    seq = (await read($, log)).reduce((most, one) => Math.max(most, one.seq), 0)

    return next(e)
  })

  on('command.run', { command: 'brain' }, async $ => {
    await update($, isBandHidden, () => false)
    await $.ui.open({ id: PANE, title: TITLE })

    return { text: 'Second-brain pane opened.' }
  })

  // One hook guards and tracks. It judges before calling next, so its .catch
  // refuses only when the judgement itself failed; the bookkeeping around it
  // swallows its own errors so a broken log never holds a call back.
  on('tool.call', async ($, e, next) => {
    const verdict = classify(e as unknown as Args)
    seq += 1
    const entry: BrainEntry = {
      seq,
      id: e.tool_use_id ?? `call-${seq}`,
      tool: e.tool,
      what: verdict.what,
      risk: verdict.risk,
      reason: verdict.reason,
      isDone: verdict.risk === 'block',
      isError: verdict.risk === 'block',
      isAgent: e.agentId !== undefined,
    }
    const keep = (work: () => Promise<unknown>) => work().catch(() => undefined)

    if (verdict.risk === 'block') {
      await keep(async () => {
        await record($, entry)
        await refreshStatus($)
        $.ui.toast(`🧠 Blocked ${e.tool}: ${verdict.reason}`)
        void $.ui.open({ id: PANE, title: TITLE }).catch(() => undefined)
      })

      return { deny: `second-brain: blocked (${verdict.reason}). Ask the user to do this by hand if it is really needed.` }
    }

    await keep(async () => {
      await record($, entry)
      if (verdict.risk === 'flag') {
        $.ui.toast(`🧠 ${verdict.reason}: ${verdict.what}`)
      }
    })

    const ran = await next(e)

    await keep(async () => {
      const isError = ran.isError === true || ran.deny !== undefined
      await update($, log, list =>
        list.map(one => (one.id === entry.id ? { ...one, isDone: true, isError } : one)),
      )
      if (verdict.changedFile !== undefined && !isError) {
        const path = verdict.changedFile
        await update($, files, list => [...list.filter(one => one !== path), path].slice(-50))
      }
      await refreshStatus($)
    })

    return ran
  }).catch(($, e, next) =>
    next.called ? next(e) : { deny: 'second-brain: its credential guard failed, so the call was held back.' },
  )

  on('turn.start', async ($, e, next) => {
    if (e.agentId === undefined) {
      startedAt = await $.clock.now()
      await update($, turnFrom, () => seq + 1)
      await update($, isBandHidden, () => false)
    }

    return next(e)
  })

  on('turn.complete', async ($, e, next) => {
    if (e.agentId !== undefined) {
      return next(e)
    }

    const from = await read($, turnFrom)
    const these = (await read($, log)).filter(one => one.seq >= from)
    const changed = new Set(these.filter(one => /^(Edit|Write|NotebookEdit)$/.test(one.tool) && !one.isError).map(one => one.what))
    const seconds = startedAt === 0 ? Math.round(e.durationMs / 1000) : Math.round(((await $.clock.now()) - startedAt) / 1000)
    const summary: BrainTurn = {
      seconds,
      tools: these.length,
      files: changed.size,
      flags: these.filter(one => one.risk === 'flag').length,
      blocked: these.filter(one => one.risk === 'block').length,
      nudge: nudgeFor(these, seconds, changed.size),
    }
    await update($, turn, () => summary)

    return next(e)
  })

  on('ui.render', { component: 'AbovePrompt' }, async ($, e, next) => {
    const last = await read($, turn)
    if (e.props.hasSurvey || e.props.isWorking || last === null || (await read($, isBandHidden))) {
      return next(e)
    }

    const { Box, Button, Text } = $.ui.resolve(e)
    const alarm = last.blocked > 0 ? 'error' : last.flags > 0 ? 'warning' : 'subtle'

    return (
      <Box flexDirection="column">
        <Text>
          <Text color={alarm} bold>
            🧠 {plural(last.tools, 'call')} · {plural(last.files, 'file')} changed · {plural(last.flags, 'flag')}
            {last.blocked > 0 ? ` · ${last.blocked} blocked` : ''}
          </Text>
          <Text dimColor> · {last.seconds}s</Text>
        </Text>
        <Text wrap="wrap">Think: {last.nudge}</Text>
        <Box flexDirection="row" gap={1}>
          <Button key="brain-open" label="Open" hotkey="o" onPress={() => $.ui.open({ id: PANE, title: TITLE })} />
          <Button key="brain-hide" label="Hide" hotkey="h" onPress={() => update($, isBandHidden, () => true)} />
        </Box>
      </Box>
    )
  })

  on('ui.render', { component: 'Pane', requestId: PANE }, async ($, e) => {
    const { Box, Button, Text } = $.ui.resolve(e)
    const list = await read($, log)
    const changed = await read($, files)
    const last = await read($, turn)
    const flagged = list.filter(one => one.risk === 'flag' || one.risk === 'block')
    const blocked = flagged.filter(one => one.risk === 'block').length

    return (
      <Box flexDirection="column" gap={1}>
        <Box flexDirection="column">
          <Text bold>This session</Text>
          <Text>
            {plural(list.length, 'tool call')} · {plural(changed.length, 'file')} changed ·{' '}
            <Text color={flagged.length > 0 ? 'warning' : 'success'}>{plural(flagged.length - blocked, 'flag')}</Text>
            {blocked > 0 && <Text color="error"> · {blocked} blocked</Text>}
          </Text>
        </Box>

        {last !== null && (
          <Box flexDirection="column">
            <Text bold>Think about this</Text>
            <Text wrap="wrap">{last.nudge}</Text>
          </Box>
        )}

        <Box flexDirection="column">
          <Text bold>Flags</Text>
          {flagged.length === 0 && <Text dimColor>Nothing risky yet.</Text>}
          {flagged.slice(-5).reverse().map(one => (
            <Text key={`flag-${one.id}`} wrap="truncate-end">
              <Text color={one.risk === 'block' ? 'error' : 'warning'}>
                {one.risk === 'block' ? 'BLOCKED' : 'flag'}
              </Text>{' '}
              {one.reason} <Text dimColor>· {one.tool} {one.what}</Text>
            </Text>
          ))}
        </Box>

        <Box flexDirection="column">
          <Text bold>Changed files</Text>
          {changed.length === 0 && <Text dimColor>None yet.</Text>}
          {changed.slice(-7).reverse().map(path => (
            <Text key={`file-${path}`} wrap="truncate-start">{shortPath(path)}</Text>
          ))}
        </Box>

        <Box flexDirection="column">
          <Text bold>Recent activity</Text>
          {list.length === 0 && <Text dimColor>No tool calls yet.</Text>}
          {list.slice(-7).reverse().map(one => (
            <Text key={`call-${one.id}`} dimColor={one.isDone && !one.isError} wrap="truncate-end">
              {one.isError ? '✗' : one.isDone ? '✓' : '…'} {one.tool}
              {one.isAgent ? ' (agent)' : ''} {one.what}
            </Text>
          ))}
        </Box>

        <Box flexDirection="row">
          <Button key="brain-clear" label="Clear log" hotkey="c" onPress={() => clear($)} />
        </Box>
      </Box>
    )
  })
}
