<script setup lang="ts">
import { ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuth } from '@/auth'

const auth = useAuth()
const route = useRoute()
const router = useRouter()

const username = ref('')
const password = ref('')
const error = ref('')
const submitting = ref(false)

function safeNext(value: unknown): string {
  if (typeof value !== 'string') {
    return '/'
  }
  if (!value.startsWith('/') || value.startsWith('//') || value.includes('\\')) {
    return '/'
  }
  return value
}

async function handleSubmit() {
  error.value = ''
  submitting.value = true
  try {
    await auth.login(username.value, password.value)
    await router.push(safeNext(route.query.next))
  } catch (err) {
    error.value = err instanceof Error ? err.message : 'Login failed'
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <section class="login-page">
    <form class="card login-card" @submit.prevent="handleSubmit">
      <h1>BrowS3r</h1>
      <p class="muted">Sign in to manage your files.</p>

      <p v-if="error" class="alert error">{{ error }}</p>

      <label>
        Username
        <input v-model="username" type="text" name="username" autocomplete="username" required />
      </label>

      <label>
        Password
        <input
          v-model="password"
          type="password"
          name="password"
          autocomplete="current-password"
          required
        />
      </label>

      <button type="submit" class="button primary" :disabled="submitting">
        {{ submitting ? 'Signing in…' : 'Login' }}
      </button>
    </form>
  </section>
</template>
