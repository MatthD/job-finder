<template>
  <div class="jf-card-stage">
    <div v-if="!currentJob" class="box has-text-centered py-6">
      <b-icon icon="cards-outline" size="is-large" type="is-primary" />
      <h2 class="title is-4 mt-3">Aucune nouvelle offre à swiper</h2>
      <p class="subtitle is-6 has-text-grey">
        Lancez un scan multi-APIs ou ajustez vos filtres pour découvrir de nouvelles opportunités.
      </p>
      <b-button type="is-primary" icon-left="radar" :loading="loading" @click="runSearch">
        Scanner les 7 APIs maintenant
      </b-button>
    </div>

    <div v-else>
      <!-- Progress indicator -->
      <div class="is-flex is-justify-content-space-between is-align-items-center mb-3 px-1">
        <span class="tag is-rounded is-light">
          Offre {{ 1 }} / {{ pendingJobs.length }} restantes
        </span>
        <span class="is-size-7 has-text-grey">
          Glissez la carte ou utilisez les contrôles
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
          LIKER ❤️
        </div>
        <div v-if="dragX < -35" class="jf-stamp jf-stamp-pass" :style="{ opacity: Math.min(1, -dragX / 110) }">
          PASSER ✖
        </div>

        <!-- Top row: Logo + Company Name + Match % -->
        <div class="is-flex is-justify-content-space-between is-align-items-start mb-4" style="gap: 1rem;">
          <div class="is-flex is-align-items-center" style="gap: 1rem;">
            <img
              v-if="currentJob.company_logo && !logoFailed"
              :src="currentJob.company_logo"
              :alt="currentJob.company_name"
              class="jf-company-logo"
              @error="logoFailed = true"
            />
            <div v-else class="jf-company-avatar">
              {{ currentJob.company_name.slice(0, 2).toUpperCase() }}
            </div>

            <div>
              <div class="is-size-4 has-text-weight-bold has-text-dark">
                {{ currentJob.company_name }}
              </div>
              <div class="is-flex is-flex-wrap-wrap mt-1" style="gap: 0.4rem;">
                <span class="tag is-info is-light has-text-weight-semibold">
                  {{ formatContractLabel(currentJob.contract_type) }}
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

          <!-- AI Match Badge -->
          <div class="has-text-right">
            <span
              class="tag is-large is-rounded has-text-weight-bold"
              :class="matchBadgeClass(currentJob.match_score)"
            >
              {{ currentJob.match_score }}% Match
            </span>
          </div>
        </div>

        <!-- Job Title -->
        <h2 class="title is-4 mb-4">{{ currentJob.title }}</h2>

        <!-- Big Policy + Salary Blocks -->
        <div class="columns is-variable is-3 mb-3">
          <div class="column is-6">
            <div class="jf-big-metric">
              <div class="is-size-7 has-text-grey has-text-weight-semibold is-uppercase mb-1">
                Politique Remote / Lieu
              </div>
              <div class="jf-big-value has-text-primary">
                <b-icon icon="home-city-outline" size="is-small" class="mr-1" />
                {{ formatRemoteLabel(currentJob.remote_policy, currentJob.city) }}
              </div>
            </div>
          </div>

          <div class="column is-6">
            <div class="jf-big-metric">
              <div class="is-size-7 has-text-grey has-text-weight-semibold is-uppercase mb-1">
                {{ currentJob.is_tjm ? 'TJM' : 'Salaire' }}
              </div>
              <div class="jf-big-value" :class="currentJob.salary_display ? 'has-text-success-dark' : 'has-text-grey'">
                <b-icon icon="cash-multiple" size="is-small" class="mr-1" />
                {{ currentJob.salary_display || 'Non communiqué' }}
              </div>
            </div>
          </div>
        </div>

        <!-- Desktop Keyboard / Mouse Controls (distinct from touch swipe) -->
        <div class="jf-desktop-controls mt-4 pt-3" style="border-top: 1px solid #f1f5f9;">
          <div class="is-flex is-justify-content-space-between is-align-items-center">
            <b-button
              type="is-danger"
              outlined
              size="is-medium"
              icon-left="close"
              @click="passCurrent"
            >
              Passer <span class="jf-kbd ml-2">←</span>
            </b-button>

            <b-button
              type="is-light"
              size="is-small"
              icon-left="arrow-down"
              @click="scrollToDetails"
            >
              Détails <span class="jf-kbd ml-1">↓</span>
            </b-button>

            <b-button
              type="is-success"
              size="is-medium"
              icon-left="heart"
              @click="likeCurrent"
            >
              Liker <span class="jf-kbd ml-2">→</span>
            </b-button>
          </div>
        </div>
      </div>

      <!-- Mobile Touch Action Buttons (floating style below card) -->
      <div class="jf-mobile-controls is-flex is-justify-content-center mt-4" style="gap: 1.5rem;">
        <b-button
          type="is-danger"
          rounded
          size="is-large"
          icon-left="close"
          @click="passCurrent"
        />
        <b-button
          type="is-info"
          rounded
          size="is-large"
          icon-left="open-in-new"
          @click="openOfferAndApply(currentJob)"
        />
        <b-button
          type="is-success"
          rounded
          size="is-large"
          icon-left="heart"
          @click="likeCurrent"
        />
      </div>

      <!-- Scrollable Details Section directly below the Tinder Profile -->
      <div ref="detailsRef" class="box mt-5 p-5" style="border-radius: 20px;">
        <div class="is-flex is-justify-content-space-between is-align-items-center mb-3">
          <h3 class="title is-5 mb-0">Détail de l'offre & Matching IA</h3>
          <span v-if="currentJob.published_at" class="is-size-7 has-text-grey">
            Publiée : {{ formatDate(currentJob.published_at) }}
          </span>
        </div>

        <div v-if="currentJob.match_reasons.length" class="notification is-primary is-light py-3 px-4 mb-4">
          <p class="has-text-weight-semibold mb-1">Analyse IA ({{ currentJob.match_score }}%)</p>
          <ul class="ml-4" style="list-style: disc;">
            <li v-for="(r, idx) in currentJob.match_reasons" :key="idx">{{ r }}</li>
          </ul>
        </div>

        <div class="content" style="white-space: pre-line; line-height: 1.65;">
          {{ currentJob.description || 'Aucune description détaillée fournie par la source.' }}
        </div>

        <hr />

        <div class="is-flex is-justify-content-space-between is-align-items-center is-flex-wrap-wrap" style="gap: 0.75rem;">
          <div class="is-size-7 has-text-grey">
            Cliquer sur le lien déplace automatiquement l'offre dans <strong>Postulé</strong>.
          </div>
          <b-button
            type="is-primary"
            size="is-medium"
            icon-right="open-in-new"
            @click="openOfferAndApply(currentJob)"
          >
            Voir l'offre & Postuler
          </b-button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import {
  formatContractLabel,
  formatRemoteLabel,
  formatSourceLabel,
} from '~/composables/useJobFinder'

const { jobs, loading, runSearch, updateJobStatus, openOfferAndApply } = useJobFinder()

const pendingJobs = computed(() => jobs.value.filter((j) => j.status === 'new'))
const currentJob = computed(() => pendingJobs.value[0] || null)

const logoFailed = ref(false)
watch(currentJob, () => {
  logoFailed.value = false
  dragX.value = 0
})

const detailsRef = ref<HTMLElement | null>(null)
function scrollToDetails() {
  detailsRef.value?.scrollIntoView({ behavior: 'smooth' })
}

// Drag / Swipe logic
const isDragging = ref(false)
const startX = ref(0)
const dragX = ref(0)

const cardStyle = computed(() => {
  const rotate = dragX.value * 0.045
  return {
    transform: `translateX(${dragX.value}px) rotate(${rotate}deg)`,
    transition: isDragging.value ? 'none' : 'transform 0.22s ease-out',
  }
})

function onPointerDown(e: PointerEvent) {
  if ((e.target as HTMLElement).closest('button, a')) return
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
  if (!currentJob.value) return
  const id = currentJob.value.id
  dragX.value = 0
  await updateJobStatus(id, 'liked')
}

async function passCurrent() {
  if (!currentJob.value) return
  const id = currentJob.value.id
  dragX.value = 0
  await updateJobStatus(id, 'passed')
}

// Keyboard shortcuts for desktop
function handleKeydown(e: KeyboardEvent) {
  if (!currentJob.value) return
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
    scrollToDetails()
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

function matchBadgeClass(score: number) {
  if (score >= 78) return 'is-success'
  if (score >= 55) return 'is-warning'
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
