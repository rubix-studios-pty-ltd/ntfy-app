import { type RulesType, type StatusType } from '@/schema/automation'

export const baseStatus = (): RulesType => {
  return {
    id: crypto.randomUUID(),
    active: true,
    name: '',
    topic: '',
    serverId: '',
    matchType: 'equals',
    matchValue: '',
    actionType: 'runProgram',
    actionValue: '',
    arguments: undefined,
    workingDirectory: undefined,
    status: 'never',
  }
}

export const status = (status: StatusType) => {
  switch (status) {
    case 'success':
      return 'Success'
    case 'failed':
      return 'Failed'
    case 'never':
      return 'Never ran'
  }
}

export const statusStyle = (status: StatusType) => {
  switch (status) {
    case 'success':
      return 'font-semibold text-success-foreground'
    case 'failed':
      return 'font-semibold text-danger-foreground'
    case 'never':
      return 'font-semibold'
  }
}
