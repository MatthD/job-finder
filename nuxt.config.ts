export default defineNuxtConfig({
  ssr: false,
  devtools: { enabled: false },
  compatibilityDate: '2025-07-15',
  modules: [],
  css: [
    '@mdi/font/css/materialdesignicons.min.css',
    'buefy/dist/css/buefy.min.css',
    '~/assets/styles/main.scss',
  ],
  app: {
    head: {
      title: 'RoleScout — CDI & Freelance',
      link: [
        { rel: 'icon', type: 'image/png', href: '/rolescout-logo.png' },
      ],
      meta: [
        { name: 'viewport', content: 'width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no' },
      ],
    },
  },
  vite: {
    clearScreen: false,
    server: {
      strictPort: true,
    },
  },
})
