'use client'

import { Button } from '@/components/ui/button'

const refreshEvent = 'refresh'

export function Refresh() {
  return (
    <Button
      className="cursor-pointer bg-primary hover:bg-primary-hover transition-all duration-500"
      onClick={() => window.dispatchEvent(new Event(refreshEvent))}
    >
      Refresh
    </Button>
  )
}
