'use client'

import { useEffect } from 'react'
import { isTauri } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

import { preference } from '@/lib/tauri/ntfy'
import { type Preferences } from '@/types/ntfy'

export function Appearance() {
  useEffect(() => {
    if (!isTauri()) return

    let active = true
    let changed = false
    const apply = (colour: Preferences['colour']) => {
      if (active) document.documentElement.dataset.colour = colour
    }

    const subscription = listen<Preferences['colour']>('ntfy:colour', ({ payload }) => {
      changed = true
      apply(payload)
    })

    void subscription
      .then(async () => {
        if (!active) return
        const settings = await preference()
        if (!changed) apply(settings.colour)
      })
      .catch(console.error)

    return () => {
      active = false
      void subscription.then((unlisten) => unlisten()).catch(console.error)
    }
  }, [])

  return null
}
