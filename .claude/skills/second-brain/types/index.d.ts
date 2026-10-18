export type BrainRisk = 'none' | 'note' | 'flag' | 'block'

export type BrainEntry = {
  seq: number
  id: string
  tool: string
  what: string
  risk: BrainRisk
  reason?: string
  isDone: boolean
  isError: boolean
  isAgent: boolean
}

export type BrainTurn = {
  seconds: number
  tools: number
  files: number
  flags: number
  blocked: number
  nudge: string
}

declare module 'claude-code' {
  interface PluginState {
    'second-brain': {
      log: BrainEntry[]
      files: string[]
      turn: BrainTurn | null
      turnFrom: number
      isBandHidden: boolean
    }
  }
}
