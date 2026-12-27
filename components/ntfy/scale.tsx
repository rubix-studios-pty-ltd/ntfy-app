'use client'

import { useEffect } from 'react'
import { isTauri } from '@tauri-apps/api/core'

import { preference } from '@/lib/tauri/ntfy'

export function UIScale() {
  useEffect(() => {
    if (!isTauri()) return

    void preference().catch((error) => console.error('Failed to restore UI scale', error))
  }, [])

  return null
}
