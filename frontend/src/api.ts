export interface User {
  id: string
  username: string
  email: string | null
  created_at: string
}

export interface S3Object {
  key: string
  name: string
  full_path: string
  size: number | null
  last_modified: string | null
  is_directory: boolean
}

export interface BrowseResult {
  path: string
  files: S3Object[]
  directories: S3Object[]
}

export interface SessionState {
  authenticated: boolean
  user: User | null
}

export class ApiError extends Error {
  status: number

  constructor(status: number, message: string) {
    super(message)
    this.name = 'ApiError'
    this.status = status
  }
}

function encodePath(path: string): string {
  return path
    .split('/')
    .map((segment) => encodeURIComponent(segment))
    .join('/')
}

async function request<T>(url: string, options: RequestInit = {}): Promise<T> {
  const response = await fetch(url, {
    credentials: 'include',
    ...options,
  })

  if (response.status === 204) {
    return undefined as T
  }

  const contentType = response.headers.get('content-type') ?? ''
  const data: unknown = contentType.includes('application/json')
    ? await response.json()
    : await response.text()

  if (!response.ok) {
    const message =
      typeof data === 'object' && data !== null && 'error' in data
        ? String((data as { error: unknown }).error)
        : `Request failed (${response.status})`
    throw new ApiError(response.status, message)
  }

  return data as T
}

export const api = {
  getSession: () => request<SessionState>('/api/session'),

  login: (username: string, password: string) =>
    request<User>('/api/login', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ username, password }),
    }),

  logout: () => request<void>('/api/logout', { method: 'POST' }),

  browse: (path: string) =>
    request<BrowseResult>(path ? `/api/browse/${encodePath(path)}` : '/api/browse'),

  createDirectory: (path: string, newDir: string) =>
    request<{ path: string }>('/api/directories', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ path, new_dir: newDir }),
    }),

  deleteObject: (path: string) =>
    request<void>(`/api/objects/${encodePath(path)}`, { method: 'DELETE' }),

  uploadFile: (path: string, file: File) => {
    const form = new FormData()
    form.append('path', path)
    form.append('file', file)
    return request<{ path: string }>('/api/upload', {
      method: 'POST',
      body: form,
    })
  },

  downloadUrl: (path: string) => `/api/download/${encodePath(path)}`,

  listUsers: () => request<User[]>('/api/users'),
}
