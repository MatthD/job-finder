<template>
  <div class="jf-shell">
    <RoleScoutSplash />
    <RoleScoutAiLoader />
    <!-- Top Navigation -->
    <header class="jf-navbar is-flex is-justify-content-space-between is-align-items-center is-flex-wrap-wrap" style="gap: 0.75rem;">
      <div class="is-flex is-align-items-center" style="gap: 0.65rem;">
        <img src="/rolescout-logo.png" alt="RoleScout" class="jf-brand-logo" />
        <div>
          <div class="has-text-weight-bold is-size-5" style="line-height: 1.1;">RoleScout</div>
          <div class="is-size-7 has-text-grey has-text-weight-medium">{{ t('app.tagline') }}</div>
        </div>
      </div>

      <div class="buttons mb-0 is-align-items-center">
        <b-select
          :model-value="locale"
          size="is-small"
          class="mr-2"
          :aria-label="t('nav.language')"
          @update:model-value="onLocaleChange"
        >
          <option v-for="lang in locales" :key="lang.code" :value="lang.code">
            {{ lang.flag }} {{ lang.label }}
          </option>
        </b-select>

        <b-button
          :type="activeTab === 'swipe' ? 'is-primary' : 'is-light'"
          icon-left="cards"
          @click="activeTab = 'swipe'"
        >
          {{ t('nav.discover') }}
          <span v-if="pendingCount > 0" class="tag is-rounded is-white is-small ml-2 has-text-primary has-text-weight-bold">
            {{ pendingCount }}
          </span>
        </b-button>

        <b-button
          :type="activeTab === 'tracker' ? 'is-primary' : 'is-light'"
          icon-left="view-column"
          @click="activeTab = 'tracker'"
        >
          {{ t('nav.tracker') }}
          <span v-if="likedCount > 0" class="tag is-rounded is-white is-small ml-2 has-text-primary has-text-weight-bold">
            {{ likedCount }}
          </span>
        </b-button>

        <b-button
          :type="activeTab === 'settings' ? 'is-primary' : 'is-light'"
          icon-left="tune"
          @click="activeTab = 'settings'"
        >
          {{ t('nav.settings') }}
        </b-button>
      </div>
    </header>

    <!-- Main Workspace -->
    <main class="container is-fluid py-4 px-4" style="flex: 1;">
      <b-notification v-if="errorMsg" type="is-danger" has-icon closable @close="errorMsg = null">
        {{ errorMsg }}
      </b-notification>

      <FilterBar v-if="activeTab !== 'settings'" />

      <RoleScoutScanLoader v-if="activeTab === 'swipe'" />
      <SwipeDeck v-if="activeTab === 'swipe'" @open-settings="activeTab = 'settings'" />
      <KanbanTracker v-else-if="activeTab === 'tracker'" />
      <SettingsPanel v-else />
    </main>
  </div>
</template>

<script setup lang="ts">
import type { LocaleCode } from '~/composables/useI18n'

const { jobs, criteria, errorMsg, initData, runSearch, saveLanguagePreference } = useJobFinder()
const { locale, locales, t, setLocale, initLocale } = useI18n()
const activeTab = ref<'swipe' | 'tracker' | 'settings'>('swipe')

const pendingCount = computed(() => jobs.value.filter((j) => j.status === 'new').length)
const likedCount = computed(
  () =>
    jobs.value.filter((j) => ['liked', 'applied', 'in_process', 'rejected'].includes(j.status))
      .length
)

function onLocaleChange(code: LocaleCode) {
  setLocale(code)
  if (criteria.value && criteria.value.preferred_language !== code) {
    void saveLanguagePreference(code)
  }
}

onMounted(async () => {
  initLocale()
  await initData()
  initLocale(criteria.value?.preferred_language)
  if (jobs.value.length === 0) {
    await runSearch()
  }
})
</script>
