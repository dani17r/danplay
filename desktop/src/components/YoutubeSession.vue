<script setup>
/**
 * La sesión de YouTube con la que se baja (Ajustes): sin ella, tras varias
 * descargas seguidas YouTube pide «confirmar que no eres un robot» y no deja
 * bajar más durante un rato. Se entra desde una ventana de la app (se cierra
 * sola al entrar) o se usa la de un navegador del equipo.
 */
import { computed } from 'vue'
import { useYoutubeSession, hasSession } from '../composables/useYoutubeSession.js'
import SelectField from './ui/SelectField.vue'
import Icon from './Icon.vue'

const yt = useYoutubeSession()
const s = computed(() => yt.session.value)
const ok = computed(() => hasSession(s.value))

const line = computed(() => {
  const x = s.value
  if (!x) return ''
  if (x.source === 'window' && x.signed_in) return 'Bajas con tu cuenta de YouTube.'
  if (x.source === 'window')
    return 'Hay una sesión guardada, pero sin cuenta: entra para que YouTube no te frene.'
  if (x.source === 'browser') {
    return `Bajas con la sesión de ${x.browser?.name || 'tu navegador'}: tienes que haber entrado en YouTube allí.`
  }
  return 'Sin sesión: tras varias descargas seguidas, YouTube pide confirmar que no eres un robot y no deja bajar durante un rato.'
})

/** Los navegadores del equipo, para elegir uno (o ninguno). */
const browsers = computed(() => [
  { v: '', n: 'Ninguno' },
  ...(s.value?.browsers || []).map((b) => ({ v: b.id, n: b.name }))
])
const chosenBrowser = computed(() =>
  s.value?.source === 'browser' ? s.value.browser?.id || '' : ''
)
</script>

<template>
  <div class="yt-session">
    <p class="yt-state" :class="{ ok }" role="status">
      <Icon :n="ok ? 'checkCircle' : 'warning'" :t="14" />
      <span>{{ line }}</span>
    </p>
    <div class="btn-row">
      <button
        v-if="yt.canSignIn"
        type="button"
        class="btn"
        :class="{ primary: !ok }"
        :disabled="yt.busy.value"
        @click="yt.signIn()"
      >
        <Icon n="key" :t="13" />
        {{ s?.source === 'window' && s?.signed_in ? 'Volver a entrar…' : 'Entrar en YouTube…' }}
      </button>
      <button
        v-if="s && s.source !== 'none'"
        type="button"
        class="btn"
        :disabled="yt.busy.value"
        @click="yt.forget()"
      >
        Olvidar la sesión
      </button>
    </div>
    <div v-if="browsers.length > 1" class="yt-browser">
      <SelectField
        :model-value="chosenBrowser"
        width="220px"
        label="O usa la sesión de tu navegador"
        :options="browsers"
        :disabled="yt.busy.value"
        @update:model-value="(v) => yt.useBrowser(v ? String(v) : null)"
      />
    </div>
    <p v-if="yt.error.value" class="yt-error">{{ yt.error.value }}</p>
    <p class="yt-note">
      La ventana es YouTube de verdad: entras con tu cuenta de Google y se cierra sola. DanPlay
      guarda sus cookies de YouTube solo en este equipo, para bajar. Si prefieres, usa una cuenta
      aparte.
    </p>
  </div>
</template>

<style scoped>
.yt-session {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.yt-state {
  display: flex;
  align-items: flex-start;
  gap: 7px;
  margin: 0;
  color: var(--amber);
}
.yt-state.ok {
  color: var(--accent);
}
.yt-state .ico {
  flex-shrink: 0;
  margin-top: 2px;
}
.yt-state span {
  color: var(--text);
}
.yt-error {
  margin: 0;
  color: var(--red);
  font-size: 12px;
}
.yt-note {
  margin: 0;
  font-size: 11.5px;
  color: var(--muted2);
}
</style>
