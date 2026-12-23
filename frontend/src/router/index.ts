import { createRouter, createWebHistory } from 'vue-router'
import { useAuth } from '@/auth'
import BrowserView from '@/views/BrowserView.vue'
import LoginView from '@/views/LoginView.vue'
import UsersView from '@/views/UsersView.vue'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/',
      name: 'browser',
      component: BrowserView,
      meta: { requiresAuth: true },
    },
    {
      path: '/users',
      name: 'users',
      component: UsersView,
      meta: { requiresAuth: true },
    },
    {
      path: '/login',
      name: 'login',
      component: LoginView,
    },
    {
      path: '/:pathMatch(.*)*',
      redirect: '/',
    },
  ],
})

router.beforeEach(async (to) => {
  const auth = useAuth()
  await auth.ensureSession()

  if (to.meta.requiresAuth && !auth.state.user) {
    return { name: 'login', query: { next: to.fullPath } }
  }

  if (to.name === 'login' && auth.state.user) {
    return { name: 'browser' }
  }
})

export default router
