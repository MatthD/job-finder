<template>
  <div class="box jf-filter-sticky mb-4 p-4">
    <div class="columns is-vcentered is-variable is-3">
      <!-- Grille 2x3 des filtres à gauche -->
      <div class="column is-10-desktop is-12-mobile">
        <div class="columns is-multiline is-variable is-2 mb-0">
          <div class="column is-4-desktop is-6-tablet is-12-mobile">
            <b-field :label="t('filter.keywords')" label-position="on-border">
              <b-input
                v-model="filter.query"
                :placeholder="t('filter.keywords_placeholder')"
                clearable
                @update:model-value="onFilterChange"
              />
            </b-field>
          </div>

          <div class="column is-4-desktop is-6-tablet is-6-mobile">
            <b-field :label="t('filter.provider')" label-position="on-border">
              <b-select v-model="sourceModel" expanded @update:model-value="onSelectChange">
                <option value="">{{ t('filter.all_providers') }}</option>
                <option value="france_travail">🇫🇷 France Travail</option>
                <option value="adzuna">🔎 Adzuna</option>
                <option value="google_jobs">🌐 Google Jobs</option>
                <option value="their_stack">⚡ TheirStack</option>
                <option value="fantastic_jobs">🌟 Fantastic.jobs</option>
                <option value="greenhouse">🌱 Greenhouse</option>
                <option value="lever">⚙️ Lever</option>
                <option value="ashby">🚀 Ashby</option>
                <option value="demo">🧪 {{ t('format.source_demo') }}</option>
              </b-select>
            </b-field>
          </div>

          <div class="column is-4-desktop is-6-tablet is-6-mobile">
            <b-field :label="t('filter.contract')" label-position="on-border">
              <b-select v-model="contractModel" expanded @update:model-value="onSelectChange">
                <option value="">{{ t('filter.contract_both') }}</option>
                <option value="cdi">{{ t('filter.contract_cdi') }}</option>
                <option value="freelance">{{ t('filter.contract_freelance') }}</option>
              </b-select>
            </b-field>
          </div>

          <div class="column is-4-desktop is-6-tablet is-6-mobile">
            <b-field :label="t('filter.remote')" label-position="on-border">
              <b-select v-model="remoteModel" expanded @update:model-value="onSelectChange">
                <option value="">{{ t('filter.remote_all') }}</option>
                <option value="full_remote">{{ t('filter.remote_full') }}</option>
                <option value="hybrid">{{ t('filter.remote_hybrid') }}</option>
                <option value="onsite">{{ t('filter.remote_onsite') }}</option>
              </b-select>
            </b-field>
          </div>

          <div class="column is-4-desktop is-6-tablet is-6-mobile">
            <b-field :label="t('filter.geo')" label-position="on-border">
              <b-select v-model="geoModel" expanded @update:model-value="onGeoChange">
                <option value="">{{ t('filter.geo_all') }}</option>
                <option value="france">{{ t('geo.france') }}</option>
                <option value="germany">{{ t('geo.germany') }}</option>
                <option value="luxembourg">{{ t('geo.luxembourg') }}</option>
                <option value="united_kingdom">{{ t('geo.united_kingdom') }}</option>
                <option value="switzerland">{{ t('geo.switzerland') }}</option>
                <option value="europe">{{ t('geo.europe') }}</option>
                <option value="us">{{ t('geo.us') }}</option>
                <option value="asia">{{ t('geo.asia') }}</option>
                <option value="world">{{ t('geo.world') }}</option>
              </b-select>
            </b-field>
          </div>

          <div class="column is-4-desktop is-6-tablet is-12-mobile">
            <b-field :label="t('filter.sort')" label-position="on-border">
              <b-select v-model="filter.sort_by" expanded @update:model-value="onSelectChange">
                <option value="match_score">{{ t('filter.sort_match') }}</option>
                <option value="highest_salary">{{ t('filter.sort_salary') }}</option>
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
          {{ t('filter.scan') }}
        </b-button>

        <b-button
          type="is-warning"
          size="is-small"
          icon-left="auto-fix"
          :loading="aiLoading"
          expanded
          @click="reanalyzeAi()"
        >
          {{ t('filter.rerun_ai') }}
        </b-button>

        <div class="is-flex is-justify-content-center">
          <b-switch v-model="filter.only_with_salary" size="is-small" @update:model-value="onSelectChange">
            {{ t('filter.salary_only') }}
          </b-switch>
        </div>
      </div>
    </div>

    <div v-if="summary || jobs.length > 0" class="jf-filter-summary is-size-7 mt-2 is-flex is-flex-wrap-wrap is-align-items-center" style="gap: 0.55rem;">
      <span v-if="summary">
        ⚡ <strong>{{ loading ? (summary.total_fetched || '—') : summary.total_fetched }}</strong> {{ t('filter.summary_raw') }} →
        <strong>{{ loading && summary.total_after_dedup === 0 ? '—' : summary.total_after_dedup }}</strong> {{ t('filter.summary_unique') }}
        ({{ t('filter.summary_merged', { count: loading && summary.duplicates_merged === 0 ? '—' : summary.duplicates_merged }) }})
      </span>
      <span v-else>
        📦 <strong>{{ jobs.length }}</strong> {{ t('filter.in_db') }}
      </span>
      <span
        v-for="[src, count] in displayedSourceCounts"
        :key="src"
        class="tag is-small"
        :class="isSourceActive(src) ? 'is-primary' : 'is-dark'"
        style="cursor: pointer;"
        :title="t('filter.click_provider')"
        @click="toggleSourceTag(src)"
      >
        {{ src }}: {{ count === null ? '—' : count }}
      </span>
    </div>

    <div v-if="summary?.warnings?.length" class="mt-2 is-size-7" style="color: #fbbf24;">
      <div v-for="(w, i) in summary.warnings" :key="i">⚠️ {{ w }}</div>
    </div>

    <div v-if="loading || aiLoading" class="mt-2">
      <div v-if="loading && progressLabel" class="jf-progress-label is-size-7 mb-1">
        {{ progressLabel }}
      </div>
      <div v-else-if="aiLoading" class="jf-progress-label is-size-7 mb-1">
        {{ t('swipe.ai_running') }}
      </div>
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

const {
  jobs,
  filter,
  summary,
  loading,
  aiLoading,
  searchProgress,
  liveProviderCounts,
  runSearch,
  reanalyzeAi,
  refreshFilteredJobs,
} = useJobFinder()
const { t } = useI18n()

const progressLabel = computed(() => {
  const p = searchProgress.value
  if (!p) return ''
  if (p.phase === 'fetching') return t('progress.fetching_all')
  if (p.phase === 'provider_done') {
    const pending = Object.entries(liveProviderCounts.value)
      .filter(([, count]) => count === null)
      .map(([name]) => name)
    if (pending.length > 0) {
      return t('progress.fetching_providers', { providers: pending.slice(0, 3).join(', ') })
    }
    return t('progress.fetched_done', { count: p.fetched_so_far })
  }
  if (p.phase === 'dedup') return t('progress.dedup')
  if (p.phase === 'geo') return t('progress.geo')
  if (p.phase === 'scoring') return t('progress.scoring')
  return ''
})

const displayedSourceCounts = computed<[string, number | null][]>(() => {
  if (loading.value && Object.keys(liveProviderCounts.value).length > 0) {
    return Object.entries(liveProviderCounts.value)
  }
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
  'Fantastic.jobs': 'fantastic_jobs',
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
