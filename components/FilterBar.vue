<template>
  <div class="box jf-filter-sticky mb-4 p-4">
    <div class="columns is-vcentered is-variable is-3">
      <!-- Grille 2x3 des filtres à gauche -->
      <div class="column is-10-desktop is-12-mobile">
        <div class="columns is-multiline is-variable is-2 mb-0">
          <div class="column is-4-desktop is-6-tablet is-12-mobile">
            <b-field label="Recherche mots-clés" label-position="on-border">
              <b-input
                v-model="filter.query"
                placeholder="Rust, Nuxt, Paris..."
                clearable
                @update:model-value="onFilterChange"
              />
            </b-field>
          </div>

          <div class="column is-4-desktop is-6-tablet is-6-mobile">
            <b-field label="Provider" label-position="on-border">
              <b-select v-model="sourceModel" expanded @update:model-value="onSelectChange">
                <option value="">🔌 Tous providers</option>
                <option value="france_travail">🇫🇷 France Travail</option>
                <option value="adzuna">🔎 Adzuna</option>
                <option value="google_jobs">🌐 Google Jobs</option>
                <option value="their_stack">⚡ TheirStack</option>
                <option value="greenhouse">🌱 Greenhouse</option>
                <option value="lever">⚙️ Lever</option>
                <option value="ashby">🚀 Ashby</option>
                <option value="demo">🧪 Démo</option>
              </b-select>
            </b-field>
          </div>

          <div class="column is-4-desktop is-6-tablet is-6-mobile">
            <b-field label="Contrat" label-position="on-border">
              <b-select v-model="contractModel" expanded @update:model-value="onSelectChange">
                <option value="">💼 CDI &amp; Freelance</option>
                <option value="cdi">🏢 CDI uniquement</option>
                <option value="freelance">🚀 Freelance uniquement</option>
              </b-select>
            </b-field>
          </div>

          <div class="column is-4-desktop is-6-tablet is-6-mobile">
            <b-field label="Remote" label-position="on-border">
              <b-select v-model="remoteModel" expanded @update:model-value="onSelectChange">
                <option value="">🌍 Tous modes</option>
                <option value="full_remote">🏠 Full Remote</option>
                <option value="hybrid">🔀 Hybride</option>
                <option value="onsite">📍 Sur site</option>
              </b-select>
            </b-field>
          </div>

          <div class="column is-4-desktop is-6-tablet is-6-mobile">
            <b-field label="Zone géo" label-position="on-border">
              <b-select v-model="geoModel" expanded @update:model-value="onGeoChange">
                <option value="">🌐 Toutes zones</option>
                <option value="france">🇫🇷 France</option>
                <option value="germany">🇩🇪 Allemagne</option>
                <option value="luxembourg">🇱🇺 Luxembourg</option>
                <option value="united_kingdom">🇬🇧 Grande-Bretagne</option>
                <option value="switzerland">🇨🇭 Suisse</option>
                <option value="europe">🇪🇺 Europe</option>
                <option value="us">🇺🇸 US</option>
                <option value="asia">🌏 Asie</option>
                <option value="world">🌎 World</option>
              </b-select>
            </b-field>
          </div>

          <div class="column is-4-desktop is-6-tablet is-12-mobile">
            <b-field label="Trier par" label-position="on-border">
              <b-select v-model="filter.sort_by" expanded @update:model-value="onSelectChange">
                <option value="match_score">🎯 Meilleur matching</option>
                <option value="highest_salary">💰 Salaire le plus haut</option>
              </b-select>
            </b-field>
          </div>
        </div>
      </div>

      <!-- Bouton Scan + Relancer IA + Toggle Salaire à droite -->
      <div class="column is-2-desktop is-12-mobile is-flex is-flex-direction-column is-align-items-stretch" style="gap: 0.5rem;">
        <b-button
          type="is-primary"
          icon-left="radar"
          :loading="loading"
          expanded
          @click="runSearch"
        >
          Scanner 7 APIs
        </b-button>

        <b-button
          type="is-warning"
          size="is-small"
          icon-left="auto-fix"
          :loading="aiLoading"
          expanded
          @click="reanalyzeAi()"
        >
          ✨ Relancer l'IA
        </b-button>

        <div class="is-flex is-justify-content-center">
          <b-switch v-model="filter.only_with_salary" size="is-small" @update:model-value="onSelectChange">
            💰 Salaire exposé
          </b-switch>
        </div>
      </div>
    </div>

    <div v-if="summary || jobs.length > 0" class="is-size-7 mt-2 is-flex is-flex-wrap-wrap is-align-items-center" style="gap: 0.55rem; color: #cbd5e1;">
      <span v-if="summary">
        ⚡ <strong>{{ summary.total_fetched }}</strong> brutes →
        <strong>{{ summary.total_after_dedup }}</strong> uniques
        ({{ summary.duplicates_merged }} doublons fusionnés)
      </span>
      <span v-else>
        📦 <strong>{{ jobs.length }}</strong> offres en base
      </span>
      <span
        v-for="[src, count] in displayedSourceCounts"
        :key="src"
        class="tag is-small"
        :class="isSourceActive(src) ? 'is-primary' : 'is-dark'"
        style="cursor: pointer;"
        title="Cliquer pour filtrer sur ce provider"
        @click="toggleSourceTag(src)"
      >
        {{ src }}: {{ count }}
      </span>
    </div>

    <div v-if="summary?.warnings?.length" class="mt-2 is-size-7" style="color: #fbbf24;">
      <div v-for="(w, i) in summary.warnings" :key="i">⚠️ {{ w }}</div>
    </div>

    <div v-if="loading || aiLoading" class="mt-2">
      <b-progress size="is-small" :type="aiLoading ? 'is-warning' : 'is-success'" />
    </div>
  </div>
</template>

<script setup lang="ts">
import {
  formatSourceLabel,
  type ApiSource,
  type ContractType,
  type GeoScope,
  type RemotePolicy,
} from '~/composables/useJobFinder'

const { jobs, filter, summary, loading, aiLoading, runSearch, reanalyzeAi, refreshFilteredJobs } = useJobFinder()

const displayedSourceCounts = computed<[string, number][]>(() => {
  if (summary.value?.source_counts?.length) {
    return summary.value.source_counts
  }
  const counts: Record<string, number> = {}
  for (const job of jobs.value) {
    for (const src of job.sources || []) {
      const label = formatSourceLabel(src)
      counts[label] = (counts[label] || 0) + 1
    }
  }
  return Object.entries(counts)
})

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

const geoModel = computed({
  get: () => filter.value.geo_scope ?? '',
  set: (v: string) => {
    filter.value.geo_scope = (v || null) as GeoScope | null
  },
})

const sourceModel = computed({
  get: () => filter.value.source ?? '',
  set: (v: string) => {
    filter.value.source = (v || null) as ApiSource | null
  },
})

const labelToApiSource: Record<string, ApiSource> = {
  'France Travail': 'france_travail',
  Adzuna: 'adzuna',
  'Google Jobs': 'google_jobs',
  TheirStack: 'their_stack',
  Greenhouse: 'greenhouse',
  Lever: 'lever',
  Ashby: 'ashby',
  Démo: 'demo',
  'Demo (Fallback)': 'demo',
}

function isSourceActive(label: string): boolean {
  const mapped = labelToApiSource[label]
  return Boolean(mapped && filter.value.source === mapped)
}

function toggleSourceTag(label: string) {
  const mapped = labelToApiSource[label]
  if (!mapped) return
  filter.value.source = filter.value.source === mapped ? null : mapped
  refreshFilteredJobs()
}

let debounceTimer: ReturnType<typeof setTimeout> | null = null
function onFilterChange() {
  if (debounceTimer) clearTimeout(debounceTimer)
  debounceTimer = setTimeout(() => {
    refreshFilteredJobs()
  }, 2000)
}

function onSelectChange() {
  if (debounceTimer) clearTimeout(debounceTimer)
  refreshFilteredJobs(true)
}

function onGeoChange() {
  if (debounceTimer) clearTimeout(debounceTimer)
  refreshFilteredJobs(false)
}
</script>
