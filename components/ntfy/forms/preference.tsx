'use client'

import { useEffect, useState } from 'react'
import { isPermissionGranted, requestPermission } from '@tauri-apps/plugin-notification'
import { Minus, Plus } from 'lucide-react'

import { Modal } from '@/components/ntfy/modal'
import { ThemeSelect } from '@/components/theme/select'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { preference } from '@/lib/tauri/ntfy'
import { type Preferences } from '@/types/ntfy'

const colours = ['default', 'cream', 'coffee', 'mist', 'mauve', 'olive', 'teal', 'cyan'] as const

type Props = {
  close: () => void
  saved: (value: Preferences) => void
}

export function PreferenceForm({ close, saved }: Props) {
  const [colour, setColour] = useState<Preferences['colour']>('default')
  const [scale, setScale] = useState(100)
  const [preview, setPreview] = useState(false)
  const [showTag, setShowTag] = useState(true)
  const [permission, setPermission] = useState('Checking…')
  const [busy, setBusy] = useState(true)
  const [error, setError] = useState('')

  useEffect(() => {
    let active = true

    void Promise.all([preference(), isPermissionGranted()])
      .then(([settings, allowed]) => {
        if (active) {
          setColour(settings.colour)
          setScale(settings.scale)
          setPreview(settings.preview)
          setShowTag(settings.showTags)
          setPermission(allowed ? 'Granted' : 'Not granted')
        }
      })
      .catch((failure) => {
        if (active) setError(String(failure))
      })
      .finally(() => {
        if (active) setBusy(false)
      })

    return () => {
      active = false
    }
  }, [])

  return (
    <Modal
      busy={busy}
      close={close}
      description="Personalise your experience and preferences."
      title="Settings"
    >
      <div className="mt-1.25 flex flex-col gap-4.5">
        <ThemeSelect />

        <div className="flex items-center justify-between gap-2 text-[11px]">
          <div className="min-w-0 flex-1 space-y-1">
            <strong>Colour</strong>
            <p className="text-muted-foreground">Choose an application theme</p>
          </div>

          <Select
            disabled={busy}
            onValueChange={(value) => setColour(value as Preferences['colour'])}
            value={colour}
          >
            <SelectTrigger className="cursor-pointer duration-500 transition-all w-32 border-border bg-card text-xs text-foreground capitalize">
              <SelectValue />
            </SelectTrigger>

            <SelectContent position="popper">
              {colours.map((value) => (
                <SelectItem
                  className="cursor-pointer transition-all duration-500 capitalize"
                  key={value}
                  value={value}
                >
                  {value}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>

        <div className="flex items-center justify-between gap-2 text-[11px]">
          <div className="min-w-0 flex-1 space-y-1">
            <strong>UI scale</strong>
            <p className="text-muted-foreground">Adjust interface scale</p>
          </div>

          <div className="flex shrink-0 items-center gap-1.5">
            <Button
              className="cursor-pointer transition-all duration-500"
              disabled={busy || scale <= 80}
              onClick={() => setScale((value) => Math.max(80, value - 10))}
              size="icon-sm"
              variant="outline"
            >
              <Minus className="size-3" />
            </Button>

            <span aria-live="polite" className="min-w-10 text-center tabular-nums">
              {scale}%
            </span>

            <Button
              className="cursor-pointer transition-all duration-500"
              disabled={busy || scale >= 150}
              onClick={() => setScale((value) => Math.min(150, value + 10))}
              size="icon-sm"
              variant="outline"
            >
              <Plus className="size-3" />
            </Button>
          </div>
        </div>

        <div className="flex items-center justify-between text-[11px]">
          <div className="min-w-0 flex-1 space-y-1">
            <strong>Notification</strong>
            <p className="text-[11px] text-muted-foreground first-letter:uppercase">
              Show message content
            </p>
          </div>

          <Checkbox
            checked={preview}
            className="cursor-pointer"
            disabled={busy}
            id="message-preview"
            onCheckedChange={(checked) => setPreview(checked === true)}
          />
        </div>

        <div className="flex items-center justify-between text-[11px]">
          <div className="min-w-0 flex-1 space-y-1">
            <strong>Tags</strong>
            <p className=" text-[11px] text-muted-foreground">Display emojis beside topic names</p>
          </div>

          <Checkbox
            checked={showTag}
            className="cursor-pointer"
            disabled={busy}
            id="tag-emojis"
            onCheckedChange={(checked) => setShowTag(checked === true)}
          />
        </div>

        {permission !== 'Granted' && (
          <div className="flex items-center justify-between text-[11px]">
            <div className="min-w-0 flex-1 space-y-1">
              <strong>Permission</strong>
              <p className="text-[11px] text-muted-foreground first-letter:uppercase">
                {permission}
              </p>
            </div>

            <Button
              className="cursor-pointer duration-500 transition-all"
              disabled={busy}
              onClick={async () => {
                setBusy(true)

                try {
                  setPermission(await requestPermission())
                } catch (failure) {
                  setError(String(failure))
                } finally {
                  setBusy(false)
                }
              }}
              size="sm"
              variant="outline"
            >
              Enable
            </Button>
          </div>
        )}

        {error && (
          <p
            className="rounded-md bg-danger-soft p-2.5 text-[11px] leading-[1.7] text-danger-foreground"
            role="alert"
          >
            {error}
          </p>
        )}

        <div className="flex justify-end gap-2 pt-1.75">
          <Button
            className="cursor-pointer duration-500 transition-all"
            disabled={busy}
            onClick={async () => {
              setBusy(true)

              try {
                const updated = await preference(preview, showTag, scale, colour)
                saved(updated)
                close()
              } catch (failure) {
                setError(String(failure))
              } finally {
                setBusy(false)
              }
            }}
            size="sm"
            type="submit"
          >
            Save
          </Button>
        </div>
      </div>
    </Modal>
  )
}
