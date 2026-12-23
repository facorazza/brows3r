<script setup lang="ts">
import { RouterLink, RouterView, useRouter } from 'vue-router'
import { useAuth } from '@/auth'

const auth = useAuth()
const router = useRouter()

async function handleLogout() {
  await auth.logout()
  await router.push({ name: 'login' })
}
</script>

<template>
  <div class="app-shell">
    <header v-if="auth.state.user" class="topbar">
      <RouterLink class="brand" :to="{ name: 'browser' }">BrowS3r</RouterLink>
      <nav class="nav">
        <RouterLink :to="{ name: 'browser' }">Files</RouterLink>
        <RouterLink :to="{ name: 'users' }">Users</RouterLink>
        <span class="username">{{ auth.state.user.username }}</span>
        <button type="button" class="button secondary" @click="handleLogout">Logout</button>
      </nav>
    </header>
    <main class="page">
      <RouterView />
    </main>
  </div>
</template>
