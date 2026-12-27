'use client'

import { useEffect } from 'react'
import { isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

import { preference } from '@/lib/tauri/ntfy'
import { type Colour } from '@/types/ntfy'

export function Appearance() {
  useEffect(() => {
    if (!isTauri()) return

    let active = true
    let changed = false
    let unlisten: (() => void) | undefined

    void listen<Colour>('ntfy:colour', ({ payload }) => {
      if (!active) return

      changed = true
      document.documentElement.dataset.colour = payload
    })
      .then((cleanup) => {
        if (active) {
          unlisten = cleanup
        } else {
          cleanup()
        }
      })
      .catch(console.error)

    void preference()
      .then((settings) => {
        if (active && !changed) {
          document.documentElement.dataset.colour = settings.colour
        }
      })
      .catch(console.error)

    return () => {
      active = false
      unlisten?.()
    }
  }, [])

  return null
}
