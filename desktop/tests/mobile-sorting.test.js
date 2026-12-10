import { describe, it, expect } from 'vitest'
import { SORTS, sortSongs, sortLabel } from '../src/mobile/sorting.js'
import { phoneReleases, RELEASES } from '../src/data/releases.js'

const songs = [
  { id: 1, title: 'Mi Gozo', artist: 'Barak', key: 'A', bpm: 140, duration: 245, added: 30 },
  { id: 2, title: 'ábba Padre', artist: '', key: '', bpm: 0, duration: 0, added: 10 },
  {
    id: 3,
    title: 'Dios Poderoso',
    artist: 'adoración La IBI',
    key: 'Bb',
    bpm: 72,
    duration: 300,
    added: 50
  },
  { id: 4, title: 'Canción 10', artist: 'Barak', key: 'A', bpm: 100, duration: 200, added: 20 },
  { id: 5, title: 'Canción 2', artist: 'Barak', key: 'A', bpm: 100, duration: 200, added: 40 }
]
const ids = (by) => sortSongs(songs, by).map((s) => s.id)

describe('the order of the phone list', () => {
  it('by title: without minding accents or capitals, and 2 before 10', () => {
    expect(ids('title')).toEqual([2, 5, 4, 3, 1])
  })

  it('by artist, key, tempo or length: what is missing goes last, and the title breaks ties', () => {
    expect(ids('artist')).toEqual([3, 5, 4, 1, 2])
    expect(ids('key')).toEqual([5, 4, 1, 3, 2])
    expect(ids('bpm')).toEqual([3, 5, 4, 1, 2])
    expect(ids('duration')).toEqual([5, 4, 1, 3, 2])
  })

  it('by the most recent first, and an unknown order leaves it by title', () => {
    expect(ids('recent')).toEqual([3, 5, 1, 4, 2])
    expect(ids('otra cosa')).toEqual(ids('title'))
    expect(sortLabel('recent')).toBe('Lo más reciente')
    expect(sortLabel('otra cosa')).toBe('Título')
  })

  it('does not touch the list it is given', () => {
    const before = songs.map((s) => s.id)
    sortSongs(songs, 'duration')
    expect(songs.map((s) => s.id)).toEqual(before)
    // la música del teléfono no trae tono ni tempo
    expect(SORTS.filter((s) => s.phone === false).map((s) => s.id)).toEqual(['key', 'bpm'])
  })
})

describe('what is new, on the phone', () => {
  it('shows each release with the phone part only, and skips the desktop-only ones', () => {
    const shown = phoneReleases()
    const only = RELEASES.filter((r) => r.phone && !r.phone.length).map((r) => r.version)
    expect(only).toContain('1.50.0')
    for (const v of only) expect(shown.some((r) => r.version === v)).toBe(false)
    const mine = shown.find((r) => r.version === '1.51.0')
    const full = RELEASES.find((r) => r.version === '1.51.0')
    expect(mine.items).toEqual(full.phone)
    expect(mine.summary).toBe(full.phoneSummary)
    // las de antes de apuntarlo, enteras
    const old = RELEASES.find((r) => !r.phone)
    expect(shown.find((r) => r.version === old.version).items).toEqual(old.items)
  })
})
