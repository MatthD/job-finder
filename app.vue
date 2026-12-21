<template>
  <div class="jf-shell">
    <!-- Top Navigation -->
    <header class="jf-navbar is-flex is-justify-content-space-between is-align-items-center is-flex-wrap-wrap" style="gap: 0.75rem;">
      <div class="is-flex is-align-items-center" style="gap: 0.65rem;">
        <b-icon icon="briefcase-search" type="is-primary" size="is-medium" />
        <div>
          <div class="has-text-weight-bold is-size-5" style="line-height: 1.1;">JobFinder</div>
          <div class="is-size-7 has-text-grey">CDI &amp; Freelance · Multi-API</div>
        </div>
      </div>

      <div class="buttons mb-0">
        <b-button
          :type="activeTab === 'swipe' ? 'is-primary' : 'is-light'"
          icon-left="cards"
          @click="activeTab = 'swipe'"
        >
          Découvrir
          <span v-if="pendingCount > 0" class="tag is-rounded is-white is-small ml-2 has-text-primary has-text-weight-bold">
            {{ pendingCount }}
          </span>
        </b-button>

        <b-button
          :type="activeTab === 'tracker' ? 'is-primary' : 'is-light'"
          icon-left="view-column"
          @click="activeTab = 'tracker'"
        >
          Suivi &amp; Historique
          <span v-if="likedCount > 0" class="tag is-rounded is-white is-small ml-2 has-text-primary has-text-weight-bold">
            {{ likedCount }}
          </span>
        </b-button>

        <b-button
          :type="activeTab === 'settings' ? 'is-primary' : 'is-light'"
          icon-left="tune"
          @click="activeTab = 'settings'"
        >
          Critères &amp; APIs
        </b-button>
      </div>
    </header>

    <!-- Main Workspace -->
    <main class="container is-fluid py-4 px-4" style="flex: 1;">
      <b-notification v-if="errorMsg" type="is-danger" has-icon closable @close="errorMsg = null">
        {{ errorMsg }}
      </b-notification>

      <FilterBar v-if="activeTab !== 'settings'" />

      <SwipeDeck v-if="activeTab === 'swipe'" @open-settings="activeTab = 'settings'" />
      <KanbanTracker v-else-if="activeTab === 'tracker'" />
      <SettingsPanel v-else />
    </main>
  </div>
</template>

<script setup lang="ts">
const { jobs, errorMsg, initData, runSearch } = useJobFinder()
const activeTab = ref<'swipe' | 'tracker' | 'settings'>('swipe')

const pendingCount = computed(() => jobs.value.filter((j) => j.status === 'new').length)
const likedCount = computed(
  () =>
    jobs.value.filter((j) => ['liked', 'applied', 'in_process', 'rejected'].includes(j.status))
      .length
)

onMounted(async () => {
  await initData()
  if (jobs.value.length === 0) {
    await runSearch()
  }
})
</script>
