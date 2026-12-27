import { type Colour } from '@/types/ntfy'

export function applyColour(colour: Colour) {
  document.documentElement.dataset.colour = colour

  try {
    localStorage.setItem('colour', colour)
  } catch (error) {
    console.error(error)
  }
}
