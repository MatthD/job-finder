<template>
  <div class="box mb-4 p-4">
    <div class="columns is-multiline is-vcentered is-variable is-2">
      <div class="column is-4-desktop is-12-mobile">
        <b-field label="Recherche mots-clés" label-position="on-border">
          <b-input
            v-model="filter.query"
            placeholder="Rust, Nuxt, Paris, Fintech..."
            icon="magnify"
            clearable
            @update:model-value="onFilterChange"
          />
        </b-field>
      </div>

      <div class="column is-2-desktop is-6-mobile">
        <b-field label="Contrat" label-position="on-border">
          <b-select v-model="contractModel" expanded @update:model-value="onFilterChange">
            <option value="">CDI & Freelance</option>
            <option value="cdi">CDI uniquement</option>
            <option value="freelance">Freelance uniquement</option>
          </b-select>
        </b-field>
      </div>

      <div class="column is-2-desktop is-6-mobile">
        <b-field label="Remote" label-position="on-border">
          <b-select v-model="remoteModel" expanded @update:model-value="onFilterChange">
            <option value="">Tous modes</option>
            <option value="full_remote">Full Remote</option>
            <option value="hybrid">Hybride</option>
            <option value="onsite">Sur site</option>
          </b-select>
        </b-field>
      </div>

      <div class="column is-2-desktop is-6-mobile">
        <b-switch v-model="filter.only_with_salary" @update:model-value="onFilterChange">
          Salaire exposé
        </b-switch>
      </div>

      <div class="column is-2-desktop is-6-mobile has-text-right">
        <b-button
          type="is-primary"
          icon-left="radar"
          :loading="loading"
          expanded
          @click="runSearch"
        >
          Scanner 7 APIs
        </b-button>
      </div>
    </div>

    <div v-if="summary" class="is-size-7 has-text-grey mt-2 is-flex is-flex-wrap-wrap" style="gap: 0.75rem;">
      <span>
        <strong>{{ summary.total_fetched }}</strong> brutes →
        <strong>{{ summary.total_after_dedup }}</strong> uniques
        ({{ summary.duplicates_merged }} doublons fusionnés par proximité)
      </span>
      <span v-for="[src, count] in summary.source_counts" :key="src" class="tag is-light is-small">
        {{ src }}: {{ count }}
      </span>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { ContractType, RemotePolicy } from '~/composables/useJobFinder'

const { filter, summary, loading, runSearch, refreshFilteredJobs } = useJobFinder()

const contractModel = computed({
  get: () => filter.value.contract_type ?? '',
  set: (v: string) => {
    filter.value.contract_type = (v || null) as ContractType | null
  },
})

const remoteModel = computed({
  get: () => filter.value.remote_policy ?? '',
  set: (v: string) => {
    filter.value.remote_policy = (v || null) as RemotePolicy | null
  },
})

let debounceTimer: ReturnType<typeof setTimeout> | null = null
function onFilterChange() {
  if (debounceTimer) clearTimeout(debounceTimer)
  debounceTimer = setTimeout(() => {
    refreshFilteredJobs()
  }, 150)
}
</script>
