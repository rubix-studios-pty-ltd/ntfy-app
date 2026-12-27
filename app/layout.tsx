import { type Metadata } from 'next'
import localFont from 'next/font/local'
import { Toaster } from 'sonner'

import { UIScale } from '@/components/ntfy/scale'
import { Appearance } from '@/components/theme/appearance'
import { ThemeProvider } from '@/components/theme/provider'
import { cn } from '@/lib/utils'

import '../styles/globals.css'

const inter = localFont({
  src: '../assets/fonts/InterVariable.woff2',
  adjustFontFallback: 'Arial',
  display: 'swap',
  preload: true,
  weight: '100 900',
  variable: '--font-inter',
})

export const metadata: Metadata = {
  title: 'Ntfy',
}

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html data-scroll-behavior="smooth" lang="en" suppressHydrationWarning>
      <body
        className={cn(inter.variable, 'bg-background-main font-sans text-foreground antialiased')}
      >
        <ThemeProvider attribute="class" defaultTheme="dark" disableTransitionOnChange enableSystem>
          {children}
          <Toaster richColors />
          <Appearance />
          <UIScale />
        </ThemeProvider>
      </body>
    </html>
  )
}
