// @ts-check
/**
 * La sesión de YouTube con la que se baja (ver `library::ytsession`), para
 * Ajustes y para el chat: qué hay, entrar desde la ventana de la app, usar la
 * de un navegador u olvidarla. Un solo estado para toda la interfaz.
 */
import { ref } from 'vue'
import { api, errorMessage } from '../api.js'

/** @typedef {import('../api.js').YoutubeSession} YoutubeSession */

/** @type {import('vue').Ref<YoutubeSession | null>} */
const session = ref(null)
const busy = ref(false)
const error = ref('')
/** Quien espera a que se cierre la ventana de YouTube. @type {Set<(s: YoutubeSession) => void>} */
const waiting = new Set()
let listening = false

function listen() {
  if (listening) return
  listening = true
  api.onYoutubeSession?.((s) => {
    session.value = s
    for (const done of waiting) done(s)
    waiting.clear()
  })
}

async function refresh() {
  try {
    session.value = await api.youtubeSession()
  } catch (e) {
    error.value = errorMessage(e)
  }
}

/**
 * Abre la ventana de YouTube y espera a que se cierre (sola, al entrar, o a
 * mano): devuelve cómo quedó la sesión, o null si no se pudo abrir.
 * @returns {Promise<YoutubeSession | null>}
 */
async function signIn() {
  listen()
  error.value = ''
  const closed = new Promise((resolve) => waiting.add(resolve))
  try {
    await api.youtubeSignIn()
  } catch (e) {
    error.value = errorMessage(e)
    return null
  }
  return /** @type {Promise<YoutubeSession>} */ (closed)
}

/** Bajar con la sesión de ese navegador (o dejar de hacerlo: null). @param {string|null} id */
async function useBrowser(id) {
  busy.value = true
  error.value = ''
  try {
    session.value = await api.setYoutubeBrowser(id)
  } catch (e) {
    error.value = errorMessage(e)
  } finally {
    busy.value = false
  }
}

async function forget() {
  busy.value = true
  error.value = ''
  try {
    session.value = await (api.canSignInYoutube ? api.youtubeSignOut() : api.forgetYoutubeSession())
  } catch (e) {
    error.value = errorMessage(e)
  } finally {
    busy.value = false
  }
}

/** Si se baja con una sesión que sirve (la cuenta, o la de un navegador). @param {YoutubeSession | null} s */
export function hasSession(s) {
  return !!s && (s.source === 'browser' || (s.source === 'window' && s.signed_in))
}

export function useYoutubeSession() {
  listen()
  if (!session.value) refresh()
  return {
    session,
    busy,
    error,
    canSignIn: !!api.canSignInYoutube,
    refresh,
    signIn,
    useBrowser,
    forget
  }
}
