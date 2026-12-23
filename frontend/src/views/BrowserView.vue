<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError, type S3Object } from '@/api'
import { useAuth } from '@/auth'

const auth = useAuth()
const route = useRoute()
const router = useRouter()

const files = ref<S3Object[]>([])
const directories = ref<S3Object[]>([])
const loading = ref(false)
const busy = ref(false)
const error = ref('')
const newDirName = ref('')
const selectedFile = ref<File | null>(null)
const uploadInput = ref<HTMLInputElement | null>(null)

const path = computed(() => {
  const value = route.query.path
  if (Array.isArray(value)) {
    return typeof value[0] === 'string' ? value[0] : ''
  }
  return typeof value === 'string' ? value : ''
})

const crumbs = computed(() => {
  const parts = path.value.split('/').filter(Boolean)
  let accumulated = ''
  return parts.map((name) => {
    accumulated = accumulated ? `${accumulated}/${name}` : name
    return { name, path: accumulated }
  })
})

function handleError(err: unknown) {
  if (err instanceof ApiError && err.status === 401) {
    auth.clearSession()
    void router.replace({ name: 'login', query: { next: route.fullPath } })
    return
  }
  error.value = err instanceof Error ? err.message : 'Something went wrong'
}

async function load() {
  loading.value = true
  error.value = ''
  try {
    const result = await api.browse(path.value)
    files.value = result.files
    directories.value = result.directories
  } catch (err) {
    handleError(err)
  } finally {
    loading.value = false
  }
}

watch(path, () => void load(), { immediate: true })

function goTo(target: string) {
  void router.push({
    name: 'browser',
    query: target ? { path: target } : {},
  })
}

function goUp() {
  const parts = path.value.split('/').filter(Boolean)
  parts.pop()
  goTo(parts.join('/'))
}

async function createDirectory() {
  const name = newDirName.value.trim()
  if (!name) {
    return
  }
  busy.value = true
  error.value = ''
  try {
    await api.createDirectory(path.value, name)
    newDirName.value = ''
    await load()
  } catch (err) {
    handleError(err)
  } finally {
    busy.value = false
  }
}

function onFileSelected(event: Event) {
  const input = event.target as HTMLInputElement
  selectedFile.value = input.files?.[0] ?? null
}

async function uploadFile() {
  if (!selectedFile.value) {
    return
  }
  busy.value = true
  error.value = ''
  try {
    await api.uploadFile(path.value, selectedFile.value)
    selectedFile.value = null
    if (uploadInput.value) {
      uploadInput.value.value = ''
    }
    await load()
  } catch (err) {
    handleError(err)
  } finally {
    busy.value = false
  }
}

async function removeItem(item: S3Object) {
  const deletePath = item.is_directory ? `${item.full_path}/` : item.full_path
  if (!window.confirm(`Delete ${item.name}?`)) {
    return
  }
  busy.value = true
  error.value = ''
  try {
    await api.deleteObject(deletePath)
    await load()
  } catch (err) {
    handleError(err)
  } finally {
    busy.value = false
  }
}

function formatSize(bytes: number | null): string {
  if (bytes === null) {
    return '-'
  }
  const units = ['B', 'KB', 'MB', 'GB']
  let value = bytes
  let unit = 0
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024
    unit += 1
  }
  return unit === 0 ? `${value} B` : `${value.toFixed(1)} ${units[unit]}`
}

function formatDate(value: string | null): string {
  if (!value) {
    return '-'
  }
  const date = new Date(value)
  return Number.isNaN(date.getTime()) ? value : date.toLocaleString()
}
</script>

<template>
  <section class="stack">
    <div class="page-header">
      <div>
        <h1>Files</h1>
        <nav class="breadcrumbs" aria-label="Breadcrumb">
          <button type="button" class="link-button" @click="goTo('')">/</button>
          <template v-for="crumb in crumbs" :key="crumb.path">
            <span>/</span>
            <button type="button" class="link-button" @click="goTo(crumb.path)">
              {{ crumb.name }}
            </button>
          </template>
        </nav>
      </div>
      <button v-if="path" type="button" class="button secondary" @click="goUp">Up one level</button>
    </div>

    <p v-if="error" class="alert error">{{ error }}</p>

    <div class="actions-grid">
      <form class="card compact-form" @submit.prevent="createDirectory">
        <h2>Create directory</h2>
        <div class="inline-form">
          <input
            v-model="newDirName"
            type="text"
            name="new_dir"
            placeholder="Directory name"
            required
          />
          <button type="submit" class="button primary" :disabled="busy">Create</button>
        </div>
      </form>

      <form class="card compact-form" @submit.prevent="uploadFile">
        <h2>Upload file</h2>
        <div class="inline-form">
          <input ref="uploadInput" type="file" name="file" required @change="onFileSelected" />
          <button type="submit" class="button primary" :disabled="busy || !selectedFile">
            Upload
          </button>
        </div>
      </form>
    </div>

    <div class="card table-card">
      <p v-if="loading" class="muted">Loading…</p>
      <p v-else-if="directories.length === 0 && files.length === 0" class="muted">
        This directory is empty.
      </p>
      <table v-else>
        <thead>
          <tr>
            <th>Name</th>
            <th>Size</th>
            <th>Last modified</th>
            <th class="actions-column">Actions</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="directory in directories" :key="directory.key">
            <td>
              <button type="button" class="link-button" @click="goTo(directory.full_path)">
                {{ directory.name }}/
              </button>
            </td>
            <td>-</td>
            <td>-</td>
            <td class="row-actions">
              <button
                type="button"
                class="button danger small"
                :disabled="busy"
                @click="removeItem(directory)"
              >
                Delete
              </button>
            </td>
          </tr>
          <tr v-for="file in files" :key="file.key">
            <td>{{ file.name }}</td>
            <td>{{ formatSize(file.size) }}</td>
            <td>{{ formatDate(file.last_modified) }}</td>
            <td class="row-actions">
              <a class="button secondary small" :href="api.downloadUrl(file.full_path)">Download</a>
              <button
                type="button"
                class="button danger small"
                :disabled="busy"
                @click="removeItem(file)"
              >
                Delete
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>
