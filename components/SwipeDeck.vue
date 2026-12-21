<template>
  <div class="jf-card-stage">
    <!-- Prompt to fill CV / LinkedIn profile if empty -->
    <div v-if="!hasProfileData" class="jf-profile-cta mb-4 is-flex is-justify-content-space-between is-align-items-center is-flex-wrap-wrap" style="gap: 0.75rem;">
      <div class="is-size-7">
        <strong>{{ t('swipe.incomplete_title') }}</strong> {{ t('swipe.incomplete_desc') }}
      </div>
      <b-button type="is-primary" size="is-small" outlined icon-left="account-edit" @click="$emit('open-settings')">
        {{ t('swipe.complete_profile') }}
      </b-button>
    </div>

    <div v-if="!currentJob" class="box has-text-centered py-6">
      <b-icon icon="cards-outline" size="is-large" type="is-primary" />
      <h2 class="title is-4 mt-3">{{ t('swipe.empty_title') }}</h2>
      <p class="subtitle is-6 has-text-grey">
        {{ t('swipe.empty_desc') }}
      </p>
      <b-button type="is-primary" icon-left="radar" :loading="loading" @click="runSearch">
        {{ t('swipe.empty_cta') }}
      </b-button>
    </div>

    <div v-else>
      <!-- Back button when inspecting an offer from Kanban / History -->
      <div v-if="readonlyMode" class="is-flex is-justify-content-space-between is-align-items-center mb-4 px-1">
        <b-button type="is-primary" size="is-medium" icon-left="arrow-left" @click="$emit('back')">
          {{ t('swipe.back_to_tracker') }}
        </b-button>
        <span class="tag is-rounded is-medium is-info is-light has-text-weight-semibold">
          {{ t('swipe.readonly_status', { status: formatStatusLabel(currentJob.status) }) }}
        </span>
      </div>

      <!-- Progress indicator -->
      <div v-else class="is-flex is-justify-content-space-between is-align-items-center mb-3 px-1">
        <span class="tag is-rounded is-light">
          {{ t('swipe.progress', { count: pendingJobs.length }) }}
        </span>
        <span v-if="aiLoading" class="tag is-rounded is-warning is-light">
          {{ t('swipe.ai_running') }}
        </span>
        <span v-else class="is-size-7 has-text-grey">
          {{ t('swipe.hint') }}
        </span>
      </div>

      <!-- Main Tinder Profile Card -->
      <div
        ref="cardRef"
        class="jf-tinder-card"
        :class="{ 'is-dragging': isDragging }"
        :style="cardStyle"
        @pointerdown="onPointerDown"
        @pointermove="onPointerMove"
        @pointerup="onPointerUp"
        @pointercancel="onPointerUp"
      >
        <div v-if="dragX > 35" class="jf-stamp jf-stamp-like" :style="{ opacity: Math.min(1, dragX / 110) }">
          {{ t('swipe.stamp_like') }}
        </div>
        <div v-if="dragX < -35" class="jf-stamp jf-stamp-pass" :style="{ opacity: Math.min(1, -dragX / 110) }">
          {{ t('swipe.stamp_pass') }}
        </div>

        <!-- Top row: Logo + Company Name + Score % (no "Match" word) -->
        <div class="is-flex is-justify-content-space-between is-align-items-start mb-4" style="gap: 1rem;">
          <div class="is-flex is-align-items-center" style="gap: 1rem;">
            <CompanyLogo :company-name="currentJob.company_name" :primary-logo="currentJob.company_logo" />

            <div>
              <div class="is-size-4 has-text-weight-bold has-text-dark">
                {{ currentJob.company_name }}
              </div>
              <div class="is-flex is-flex-wrap-wrap mt-1" style="gap: 0.4rem;">
                <span class="tag is-info is-light has-text-weight-semibold">
                  {{ formatContractLabel(currentJob.contract_type) }}
                </span>
                <span class="tag is-light has-text-weight-semibold">
                  {{ formatLanguageBadge(currentJob.language) }}
                </span>
                <span v-if="currentJob.ai_geo_scope" class="tag is-primary is-light has-text-weight-semibold">
                  {{ formatGeoScopeBadge(currentJob.ai_geo_scope) }}
                </span>
                <span
                  v-for="src in currentJob.sources"
                  :key="src"
                  class="tag is-light is-small"
                >
                  {{ formatSourceLabel(src) }}
                </span>
              </div>
            </div>
          </div>

          <div class="has-text-right">
            <b-tooltip
              position="is-left"
              multilined
              class="jf-tooltip-score"
            >
              <span
                class="tag is-large is-rounded has-text-weight-bold jf-like-btn"
                :class="likeTierClass(currentJob.match_score)"
                style="cursor: help; padding: 0.45rem 1rem !important;"
              >
                {{ currentJob.match_score }}%
              </span>
              <template #content>
                <div class="is-size-7" style="line-height: 1.5;">
                  <div class="has-text-weight-bold mb-2">
                    {{ t('swipe.score_title') }}
                  </div>
                  <div class="is-flex is-align-items-center mb-1" style="gap: 0.45rem; white-space: nowrap;">
                    <span class="jf-tier-dot jf-dot-bronze"></span>
                    <span><strong>{{ t('swipe.tier_bronze') }}</strong> — {{ t('swipe.tier_bronze_desc') }}</span>
                  </div>
                  <div class="is-flex is-align-items-center mb-1" style="gap: 0.45rem; white-space: nowrap;">
                    <span class="jf-tier-dot jf-dot-silver"></span>
                    <span><strong>{{ t('swipe.tier_silver') }}</strong> — {{ t('swipe.tier_silver_desc') }}</span>
                  </div>
                  <div class="is-flex is-align-items-center" style="gap: 0.45rem; white-space: nowrap;">
                    <span class="jf-tier-dot jf-dot-gold"></span>
                    <span><strong>{{ t('swipe.tier_gold') }}</strong> — {{ t('swipe.tier_gold_desc') }}</span>
                  </div>
                </div>
              </template>
            </b-tooltip>
          </div>
        </div>

        <!-- Job Title: Black & Underlined, with matched terms highlighted -->
        <h2 class="title is-4 mb-4 jf-job-title" v-html="highlightedTitle"></h2>

        <!-- Big Policy + Salary Blocks -->
        <div class="columns is-variable is-3 mb-3">
          <div class="column is-6">
            <div class="jf-big-metric">
              <div class="is-size-7 has-text-grey has-text-weight-semibold is-uppercase mb-1">
                {{ t('swipe.remote_policy') }}
              </div>
              <div class="jf-big-value has-text-success-dark">
                {{ formatRemoteLabel(currentJob.remote_policy, currentJob.city) }}
              </div>
            </div>
          </div>

          <div class="column is-6">
            <div class="jf-big-metric">
              <div class="is-size-7 has-text-grey has-text-weight-semibold is-uppercase mb-1">
                {{ currentJob.is_tjm ? t('swipe.tjm') : t('swipe.salary') }}
              </div>
              <div class="jf-big-value" :class="currentJob.salary_display ? 'has-text-success-dark' : 'has-text-grey'">
                💰 {{ currentJob.salary_display || t('swipe.salary_unknown') }}
              </div>
            </div>
          </div>
        </div>

        <!-- Desktop Controls: Passer (no arrow), Détails toggle, Grand Bouton Like (no arrow, gold heart, Bronze/Silver/Gold tiers) -->
        <div class="jf-desktop-controls mt-4 pt-3" style="border-top: 1px solid #f1f5f9;">
          <div class="is-flex is-justify-content-space-between is-align-items-center" style="gap: 0.75rem;">
            <b-button
              type="is-danger"
              outlined
              size="is-medium"
              :disabled="readonlyMode"
              @click="passCurrent"
            >
              {{ t('swipe.pass') }}
            </b-button>

            <b-button
              type="is-dark"
              outlined
              size="is-small"
              :icon-left="showDetails ? 'chevron-up' : 'chevron-down'"
              @click="showDetails = !showDetails"
            >
              {{ showDetails ? t('swipe.details_hide') : t('swipe.details_show') }}
            </b-button>

            <button
              type="button"
              class="button is-large jf-like-btn"
              :class="readonlyMode ? 'jf-tier-normal' : likeTierClass(currentJob.match_score)"
              :disabled="readonlyMode"
              @click="likeCurrent"
            >
              <b-icon icon="heart" class="mr-2 jf-like-heart" />
              <span>{{ t('swipe.like') }} · {{ currentJob.match_score }}%</span>
            </button>
          </div>
        </div>

        <!-- Mobile Details Toggle -->
        <div class="jf-mobile-controls has-text-centered mt-3">
          <b-button
            type="is-dark"
            outlined
            size="is-small"
            expanded
            :icon-left="showDetails ? 'chevron-up' : 'chevron-down'"
            @click="showDetails = !showDetails"
          >
            {{ showDetails ? t('swipe.details_hide') : t('swipe.details_show_mobile') }}
          </b-button>
        </div>

        <!-- Collapsible Full Offer Details INSIDE the main bubble (Anthracite gray, HTML or plain text + highlights) -->
        <div v-if="showDetails" class="jf-details-anthracite">
          <div class="is-flex is-justify-content-space-between is-align-items-center mb-3 is-flex-wrap-wrap" style="gap: 0.5rem;">
            <div class="is-flex is-align-items-center" style="gap: 0.5rem;">
              <h3 class="title is-5 mb-0">{{ t('swipe.details_title') }}</h3>
              <span class="tag is-dark is-small">{{ formatLanguageBadge(currentJob.language) }}</span>
              <span v-if="currentJob.description_is_html" class="tag is-info is-small">HTML</span>
            </div>
            <span v-if="currentJob.published_at" class="is-size-7" style="color: #cbd5e1;">
              {{ t('swipe.published') }} {{ formatDate(currentJob.published_at) }}
            </span>
          </div>

          <div
            v-if="currentJob.description_is_html"
            class="content"
            style="line-height: 1.65;"
            v-html="highlightedDescriptionHtml"
          ></div>
          <div
            v-else
            class="content"
            style="white-space: pre-line; line-height: 1.65;"
            v-html="highlightedDescriptionPlain"
          ></div>

          <hr style="background-color: #4c566a;" />

          <div class="is-flex is-justify-content-space-between is-align-items-center is-flex-wrap-wrap" style="gap: 0.75rem;">
            <div class="is-size-7" style="color: #cbd5e1;">
              {{ t('swipe.apply_hint') }}
            </div>
            <b-button
              type="is-primary"
              size="is-medium"
              icon-right="open-in-new"
              @click="openOfferAndApply(currentJob)"
            >
              {{ t('swipe.apply_btn') }}
            </b-button>
          </div>
        </div>
      </div>

      <!-- Mobile Touch Action Buttons -->
      <div class="jf-mobile-controls is-flex is-justify-content-center is-align-items-center mt-4" style="gap: 1rem;">
        <b-button type="is-danger" rounded size="is-medium" :disabled="readonlyMode" @click="passCurrent">
          {{ t('swipe.pass') }}
        </b-button>
        <b-button
          type="is-info"
          rounded
          size="is-medium"
          icon-left="open-in-new"
          @click="openOfferAndApply(currentJob)"
        />
        <button
          type="button"
          class="button is-medium jf-like-btn"
          :class="readonlyMode ? 'jf-tier-normal' : likeTierClass(currentJob.match_score)"
          :disabled="readonlyMode"
          @click="likeCurrent"
        >
          <b-icon icon="heart" class="mr-1 jf-like-heart" />
          <span>{{ currentJob.match_score }}%</span>
        </button>
      </div>

      <!-- Slot inserted below the main offer card and before the AI bubbles (e.g. follow-up comments) -->
      <slot name="after-card" />

      <!-- 1. Points essentiels de l'offre -->
      <div class="jf-ai-bubble jf-ai-summary-bubble">
        <div
          class="is-flex is-justify-content-space-between is-align-items-center mb-2 jf-bubble-header"
          @click="expandedBubbles.summary = !expandedBubbles.summary"
        >
          <div class="is-flex is-align-items-center" style="gap: 0.5rem;">
            <span class="is-size-5">✨</span>
            <h3 class="title is-6 mb-0 has-text-info-dark">{{ t('swipe.ai_summary_title') }}</h3>
          </div>
        </div>
        <div
          class="jf-bubble-body"
          :class="expandedBubbles.summary ? 'is-expanded' : 'is-collapsed'"
          @click="!expandedBubbles.summary && (expandedBubbles.summary = true)"
        >
          <ul v-if="currentJob.ai_summary?.length" class="ml-4" style="list-style: disc; line-height: 1.55;">
            <li v-for="(point, i) in currentJob.ai_summary" :key="i">{{ point }}</li>
          </ul>
          <p v-else class="is-size-7 has-text-grey">{{ t('swipe.ai_summary_empty') }}</p>
        </div>
        <div class="jf-bubble-toggle" @click="expandedBubbles.summary = !expandedBubbles.summary">
          <b-icon :icon="expandedBubbles.summary ? 'chevron-up' : 'chevron-down'" size="is-small" />
          <span>{{ expandedBubbles.summary ? t('swipe.collapse') : t('swipe.see_all') }}</span>
        </div>
      </div>

      <!-- 2. Infos sur la compagnie (inclus automatiquement dans la requête IA unique) -->
      <div class="jf-ai-bubble jf-ai-company-bubble">
        <div
          class="is-flex is-justify-content-space-between is-align-items-center mb-2 jf-bubble-header"
          @click="expandedBubbles.company = !expandedBubbles.company"
        >
          <div class="is-flex is-align-items-center" style="gap: 0.5rem;">
            <span class="is-size-5">🏢</span>
            <h3 class="title is-6 mb-0 has-text-success-dark">{{ t('swipe.ai_company_title', { company: currentJob.company_name }) }}</h3>
          </div>
        </div>
        <div
          class="jf-bubble-body"
          :class="expandedBubbles.company ? 'is-expanded' : 'is-collapsed'"
          @click="!expandedBubbles.company && (expandedBubbles.company = true)"
        >
          <div
            v-if="currentJob.ai_company_info"
            class="content mb-0"
            style="line-height: 1.65;"
            v-html="formattedCompanyInfo"
          ></div>
          <p v-else-if="aiLoading" class="is-size-7 has-text-grey">
            {{ t('swipe.ai_company_loading', { company: currentJob.company_name }) }}
          </p>
          <p v-else class="is-size-7 has-text-grey">
            {{ t('swipe.ai_company_empty') }}
          </p>
        </div>
        <div class="jf-bubble-toggle" @click="expandedBubbles.company = !expandedBubbles.company">
          <b-icon :icon="expandedBubbles.company ? 'chevron-up' : 'chevron-down'" size="is-small" />
          <span>{{ expandedBubbles.company ? t('swipe.collapse') : t('swipe.see_all') }}</span>
        </div>
      </div>

      <!-- 3. Pourquoi cette offre correspond & orientation de la discussion -->
      <div class="jf-ai-bubble jf-ai-pitch-bubble">
        <div
          class="is-flex is-justify-content-space-between is-align-items-center mb-2 jf-bubble-header"
          @click="expandedBubbles.pitch = !expandedBubbles.pitch"
        >
          <div class="is-flex is-align-items-center" style="gap: 0.5rem;">
            <span class="is-size-5">🎯</span>
            <h3 class="title is-6 mb-0 has-text-warning-dark">
              {{ t('swipe.ai_pitch_title') }}
            </h3>
          </div>
        </div>
        <div
          class="jf-bubble-body"
          :class="expandedBubbles.pitch ? 'is-expanded' : 'is-collapsed'"
          @click="!expandedBubbles.pitch && (expandedBubbles.pitch = true)"
        >
          <div class="mb-2" style="white-space: pre-line; line-height: 1.65;">
            {{ currentJob.ai_pitch }}
          </div>
          <div v-if="currentJob.matched_terms?.length" class="is-flex is-flex-wrap-wrap mt-2" style="gap: 0.35rem;">
            <span class="is-size-7 has-text-weight-semibold mr-1">{{ t('swipe.matched_terms') }}</span>
            <span
              v-for="term in currentJob.matched_terms"
              :key="term"
              class="tag is-warning is-light is-small has-text-weight-bold"
            >
              {{ term }}
            </span>
          </div>
        </div>
        <div class="jf-bubble-toggle" @click="expandedBubbles.pitch = !expandedBubbles.pitch">
          <b-icon :icon="expandedBubbles.pitch ? 'chevron-up' : 'chevron-down'" size="is-small" />
          <span>{{ expandedBubbles.pitch ? t('swipe.collapse') : t('swipe.see_all') }}</span>
        </div>
      </div>

      <!-- 4. Éléments à prendre en considération -->
      <div class="jf-ai-bubble jf-ai-missing-bubble">
        <div
          class="is-flex is-justify-content-space-between is-align-items-center mb-2 jf-bubble-header"
          @click="expandedBubbles.missing = !expandedBubbles.missing"
        >
          <div class="is-flex is-align-items-center" style="gap: 0.5rem;">
            <span class="is-size-5">⚠️</span>
            <h3 class="title is-6 mb-0 has-text-danger-dark">{{ t('swipe.ai_missing_title') }}</h3>
          </div>
        </div>
        <div
          class="jf-bubble-body"
          :class="expandedBubbles.missing ? 'is-expanded' : 'is-collapsed'"
          @click="!expandedBubbles.missing && (expandedBubbles.missing = true)"
        >
          <ul v-if="currentJob.ai_missing_points?.length" class="ml-4" style="list-style: disc; line-height: 1.55;">
            <li v-for="(gap, i) in currentJob.ai_missing_points" :key="i">{{ gap }}</li>
          </ul>
          <p v-else class="is-size-7 has-text-grey">{{ t('swipe.ai_missing_empty') }}</p>
        </div>
        <div class="jf-bubble-toggle" @click="expandedBubbles.missing = !expandedBubbles.missing">
          <b-icon :icon="expandedBubbles.missing ? 'chevron-up' : 'chevron-down'" size="is-small" />
          <span>{{ expandedBubbles.missing ? t('swipe.collapse') : t('swipe.see_all') }}</span>
        </div>
      </div>

      <!-- 5. Lettre de motivation personnalisée -->
      <div class="jf-ai-bubble jf-ai-cover-bubble">
        <div
          class="is-flex is-justify-content-space-between is-align-items-center mb-2 jf-bubble-header"
          @click="expandedBubbles.cover = !expandedBubbles.cover"
        >
          <div class="is-flex is-align-items-center" style="gap: 0.5rem;">
            <span class="is-size-5">✉️</span>
            <h3 class="title is-6 mb-0" style="color: #5b21b6;">{{ t('swipe.ai_cover_title') }}</h3>
          </div>
        </div>
        <div
          class="jf-bubble-body"
          :class="expandedBubbles.cover ? 'is-expanded' : 'is-collapsed'"
          @click="!expandedBubbles.cover && (expandedBubbles.cover = true)"
        >
          <div class="content mb-3" style="white-space: pre-line; line-height: 1.6;">
            {{ currentJob.ai_cover_letter || t('swipe.ai_cover_empty') }}
          </div>
        </div>
        <div v-if="expandedBubbles.cover && currentJob.ai_cover_letter" class="mt-2">
          <b-button
            size="is-small"
            type="is-primary"
            outlined
            icon-left="content-copy"
            @click="copyCoverLetter"
          >
            {{ copiedCover ? t('swipe.copied') : t('swipe.copy_letter') }}
          </b-button>
        </div>
        <div class="jf-bubble-toggle" @click="expandedBubbles.cover = !expandedBubbles.cover">
          <b-icon :icon="expandedBubbles.cover ? 'chevron-up' : 'chevron-down'" size="is-small" />
          <span>{{ expandedBubbles.cover ? t('swipe.collapse') : t('swipe.see_all') }}</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import {
  formatContractLabel,
  formatGeoScopeBadge,
  formatLanguageBadge,
  formatRemoteLabel,
  formatSourceLabel,
  highlightPlainText,
  renderLightMarkdown,
  sanitizeAndHighlightHtml,
  type JobOffer,
} from '~/composables/useJobFinder'

const props = defineProps<{
  jobOverride?: JobOffer | null
  readonlyMode?: boolean
}>()

defineEmits<{
  (e: 'open-settings'): void
  (e: 'back'): void
}>()

const {
  jobs,
  loading,
  aiLoading,
  companyInfoLoading,
  settings,
  hasProfileData,
  runSearch,
  reanalyzeAi,
  fetchCompanyInfo,
  updateJobStatus,
  openOfferAndApply,
} = useJobFinder()
const { t } = useI18n()

function formatStatusLabel(status: string): string {
  const key = `tracker.col_${status}`
  const label = t(key)
  return label === key ? status : label
}

const formattedCompanyInfo = computed(() => {
  if (!currentJob.value?.ai_company_info) return ''
  return renderLightMarkdown(currentJob.value.ai_company_info)
})

const pendingJobs = computed(() => jobs.value.filter((j) => j.status === 'new'))
const activeJobId = useState<string | null>('jf-active-job-id', () => null)

const currentJob = computed(() => {
  if (props.jobOverride) return props.jobOverride
  if (activeJobId.value) {
    const pinned = pendingJobs.value.find((j) => j.id === activeJobId.value)
    if (pinned) return pinned
  }
  return pendingJobs.value[0] ?? null
})

const showDetails = ref(false)
const expandedBubbles = reactive({
  summary: false,
  pitch: false,
  missing: false,
  cover: false,
  company: false,
})
const copiedCover = ref(false)
const autoAnalyzedIds = useState<Record<string, boolean>>('jf-auto-analyzed-ids', () => ({}))
const isDragging = ref(false)
const startX = ref(0)
const dragX = ref(0)

async function onSearchCompanyInfo() {
  if (!currentJob.value) return
  expandedBubbles.company = true
  await fetchCompanyInfo(currentJob.value.id)
}

watch(
  () => currentJob.value?.id,
  (newId) => {
    if (!props.jobOverride) {
      activeJobId.value = newId ?? null
    }
    showDetails.value = false
    expandedBubbles.summary = false
    expandedBubbles.pitch = false
    expandedBubbles.missing = false
    expandedBubbles.cover = false
    expandedBubbles.company = false
    copiedCover.value = false
    dragX.value = 0

    if (!newId || !currentJob.value) return
    const provider = settings.value?.ai_provider || 'none'
    if (provider === 'none') return
    if (autoAnalyzedIds.value[newId]) return

    const needsOfferAi = !currentJob.value.ai_analyzed
    const needsCompanyAi = !currentJob.value.ai_company_info

    if (needsOfferAi || needsCompanyAi) {
      autoAnalyzedIds.value[newId] = true
      reanalyzeAi(newId)
    }
  },
  { immediate: true }
)

async function copyCoverLetter() {
  if (!currentJob.value?.ai_cover_letter) return
  try {
    await navigator.clipboard.writeText(currentJob.value.ai_cover_letter)
    copiedCover.value = true
    setTimeout(() => { copiedCover.value = false }, 2000)
  } catch {
    // ignore clipboard errors
  }
}

const highlightedTitle = computed(() => {
  if (!currentJob.value) return ''
  return highlightPlainText(
    currentJob.value.title,
    currentJob.value.matched_terms || [],
    currentJob.value.matched_term_details || []
  )
})

const highlightedDescriptionPlain = computed(() => {
  if (!currentJob.value) return ''
  return highlightPlainText(
    currentJob.value.description || 'Aucune description détaillée fournie par la source.',
    currentJob.value.matched_terms || [],
    currentJob.value.matched_term_details || []
  )
})

const highlightedDescriptionHtml = computed(() => {
  if (!currentJob.value) return ''
  return sanitizeAndHighlightHtml(
    currentJob.value.description || '',
    currentJob.value.matched_terms || [],
    currentJob.value.matched_term_details || []
  )
})

// Drag / Swipe logic
const cardStyle = computed(() => {
  const rotate = dragX.value * 0.045
  return {
    transform: `translateX(${dragX.value}px) rotate(${rotate}deg)`,
    transition: isDragging.value ? 'none' : 'transform 0.22s ease-out',
  }
})

function onPointerDown(e: PointerEvent) {
  if (props.readonlyMode) return
  if ((e.target as HTMLElement).closest('button, a, .jf-details-anthracite')) return
  isDragging.value = true
  startX.value = e.clientX
  ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
}

function onPointerMove(e: PointerEvent) {
  if (!isDragging.value) return
  dragX.value = e.clientX - startX.value
}

function onPointerUp() {
  if (!isDragging.value) return
  isDragging.value = false
  if (dragX.value > 110) {
    likeCurrent()
  } else if (dragX.value < -110) {
    passCurrent()
  } else {
    dragX.value = 0
  }
}

async function likeCurrent() {
  if (props.readonlyMode || !currentJob.value) return
  const id = currentJob.value.id
  dragX.value = 0
  activeJobId.value = null
  await updateJobStatus(id, 'liked')
}

async function passCurrent() {
  if (props.readonlyMode || !currentJob.value) return
  const id = currentJob.value.id
  dragX.value = 0
  activeJobId.value = null
  await updateJobStatus(id, 'passed')
}

function handleKeydown(e: KeyboardEvent) {
  if (props.readonlyMode || !currentJob.value) return
  const tag = (e.target as HTMLElement)?.tagName
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return

  if (e.key === 'ArrowRight') {
    e.preventDefault()
    likeCurrent()
  } else if (e.key === 'ArrowLeft') {
    e.preventDefault()
    passCurrent()
  } else if (e.key === 'ArrowDown') {
    e.preventDefault()
    showDetails.value = !showDetails.value
  } else if (e.key.toLowerCase() === 'o') {
    e.preventDefault()
    openOfferAndApply(currentJob.value)
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleKeydown)
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown)
})

function likeTierClass(score: number) {
  if (score >= 80) return 'jf-tier-gold'
  if (score >= 70) return 'jf-tier-silver'
  if (score >= 50) return 'jf-tier-bronze'
  return 'jf-tier-normal'
}

function scoreTagClass(score: number) {
  if (score >= 80) return 'is-warning'
  if (score >= 70) return 'is-light'
  if (score >= 50) return 'is-primary is-light'
  return 'is-light'
}

function formatDate(iso: string) {
  try {
    return new Date(iso).toLocaleDateString('fr-FR')
  } catch {
    return iso
  }
}
</script>
