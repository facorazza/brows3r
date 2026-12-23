<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError, type User } from '@/api'
import { useAuth } from '@/auth'

const auth = useAuth()
const route = useRoute()
const router = useRouter()

const users = ref<User[]>([])
const loading = ref(true)
const error = ref('')

function formatDate(value: string): string {
  const date = new Date(value)
  return Number.isNaN(date.getTime()) ? value : date.toLocaleString()
}

onMounted(async () => {
  try {
    users.value = await api.listUsers()
  } catch (err) {
    if (err instanceof ApiError && err.status === 401) {
      auth.clearSession()
      await router.replace({ name: 'login', query: { next: route.fullPath } })
      return
    }
    error.value = err instanceof Error ? err.message : 'Failed to load users'
  } finally {
    loading.value = false
  }
})
</script>

<template>
  <section class="stack">
    <div class="page-header">
      <h1>Users</h1>
    </div>

    <p v-if="error" class="alert error">{{ error }}</p>

    <div class="card table-card">
      <p v-if="loading" class="muted">Loading…</p>
      <table v-else>
        <thead>
          <tr>
            <th>Username</th>
            <th>Email</th>
            <th>Created at</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="user in users" :key="user.id">
            <td>{{ user.username }}</td>
            <td>{{ user.email ?? '-' }}</td>
            <td>{{ formatDate(user.created_at) }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>
