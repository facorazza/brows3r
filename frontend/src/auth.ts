import { reactive } from 'vue'
import { api, type User } from '@/api'

const state = reactive<{ user: User | null; loaded: boolean }>({
  user: null,
  loaded: false,
})

let pending: Promise<User | null> | null = null

async function ensureSession(): Promise<User | null> {
  if (state.loaded) {
    return state.user
  }
  if (!pending) {
    pending = api
      .getSession()
      .then((session) => {
        state.user = session.user
        state.loaded = true
        return state.user
      })
      .finally(() => {
        pending = null
      })
  }
  return pending
}

async function login(username: string, password: string): Promise<User> {
  const user = await api.login(username, password)
  state.user = user
  state.loaded = true
  return user
}

async function logout(): Promise<void> {
  await api.logout()
  state.user = null
  state.loaded = true
}

function clearSession(): void {
  state.user = null
  state.loaded = true
}

export function useAuth() {
  return { state, ensureSession, login, logout, clearSession }
}
