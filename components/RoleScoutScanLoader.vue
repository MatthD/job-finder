<template>
  <div v-if="loading && isScanning" class="rs-scan-card mb-4">
    <div class="rs-scan-row">
      <!-- Compact animated Scouter visor (no v-if swapping => zero flicker) -->
      <svg
        class="rs-scan-svg"
        viewBox="0 0 640 240"
        fill="none"
        xmlns="http://www.w3.org/2000/svg"
      >
        <defs>
          <linearGradient id="rs-scan-visor-bg" x1="0" y1="0" x2="1" y2="0">
            <stop offset="0%" stop-color="#0ea5e9" stop-opacity="0.9" />
            <stop offset="72%" stop-color="#10b981" stop-opacity="0.9" />
            <stop offset="72%" stop-color="#ef4444" stop-opacity="0.92" />
            <stop offset="100%" stop-color="#dc2626" stop-opacity="0.92" />
          </linearGradient>
          <clipPath id="rs-scan-clip">
            <rect x="26" y="34" width="486" height="172" rx="34" />
          </clipPath>
        </defs>

        <rect x="14" y="22" width="510" height="196" rx="44" fill="#cbd5e1" stroke="#94a3b8" stroke-width="4" />
        <rect x="26" y="34" width="486" height="172" rx="34" fill="url(#rs-scan-visor-bg)" />

        <g clip-path="url(#rs-scan-clip)">
          <g opacity="0.14" stroke="#ffffff" stroke-width="1.5">
            <line x1="26" y1="74" x2="512" y2="74" />
            <line x1="26" y1="120" x2="512" y2="120" />
            <line x1="26" y1="166" x2="512" y2="166" />
          </g>

          <!-- Scanning layer: smoothly fades out during lock -->
          <g class="rs-layer" :class="{ 'is-hidden': Boolean(lockedProvider) }">
            <rect
              class="rs-scan-beam-loop"
              x="26"
              y="34"
              width="54"
              height="172"
              fill="#ffffff"
              opacity="0.24"
            />
            <g class="rs-loop-pass rs-loop-1">
              <rect x="0" y="16" width="68" height="48" rx="8" fill="#ffffff" opacity="0.75" />
              <path d="M22 16 V10 C22 6 25 4 29 4 H39 C43 4 46 6 46 10 V16" stroke="#ffffff" stroke-width="6" fill="none" opacity="0.75" />
            </g>
            <g class="rs-loop-pass rs-loop-2">
              <rect x="0" y="16" width="68" height="48" rx="8" fill="#ffffff" opacity="0.88" />
              <path d="M22 16 V10 C22 6 25 4 29 4 H39 C43 4 46 6 46 10 V16" stroke="#ffffff" stroke-width="6" fill="none" opacity="0.88" />
            </g>
          </g>

          <!-- Lock-on layer: always mounted, smoothly fades & scales in without flicker -->
          <g
            class="rs-layer rs-lock-layer"
            :class="{ 'is-locked': Boolean(lockedProvider) }"
            transform="translate(154, 72)"
          >
            <g class="rs-lock-case" transform="translate(0, 12)">
              <rect x="14" y="18" width="84" height="58" rx="10" fill="#ffffff" />
              <path d="M40 18 V10 C40 6 44 3 49 3 H63 C68 3 72 6 72 10 V18" stroke="#ffffff" stroke-width="7" fill="none" />
              <rect x="48" y="42" width="16" height="10" rx="3" fill="#0ea5e9" />
            </g>
            <g class="rs-lock-reticle" stroke-width="8" stroke-linecap="round" stroke-linejoin="round" fill="none">
              <path d="M-8 22 V-4 H20" />
              <path d="M92 -4 H120 V22" />
              <path d="M-8 78 V104 H20" />
              <path d="M92 104 H120 V78" />
            </g>
          </g>

          <line x1="376" y1="34" x2="376" y2="206" stroke="#ffffff" stroke-width="2" opacity="0.25" />
        </g>

        <rect x="518" y="72" width="32" height="96" rx="6" fill="#cbd5e1" />
        <rect x="546" y="12" width="24" height="216" rx="8" fill="#94a3b8" />
        <path d="M566 28 H598 L624 58 V182 L598 212 H566 Z" fill="#cbd5e1" stroke="#64748b" stroke-width="4" />
        <rect x="582" y="74" width="26" height="92" rx="6" fill="#475569" />
      </svg>

      <!-- Fixed-width status text box so content changes never resize/shift the card -->
      <div class="rs-scan-info">
        <div class="rs-scan-title has-text-weight-bold is-size-6">
          <template v-if="lockedProvider">
            🎯 {{ lockedProvider.name }} — {{ lockedProvider.count }}
          </template>
          <template v-else>
            {{ statusTitle }}
          </template>
        </div>
        <div class="rs-scan-sub is-size-7 mt-1">
          {{ doneCount }} / {{ totalProviders }} APIs
          <span v-if="searchProgress?.fetched_so_far"> · {{ searchProgress.fetched_so_far }} {{ t('filter.summary_raw') }}</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
const { loading, searchProgress, liveProviderCounts } = useJobFinder()
const { t } = useI18n()

const lockedProvider = ref<{ name: string; count: number } | null>(null)
const lockSeq = ref(0)
let lockTimer: ReturnType<typeof setTimeout> | null = null

const isScanning = computed(() => Boolean(searchProgress.value))

const totalProviders = computed(() => Object.keys(liveProviderCounts.value).length || 8)
const doneCount = computed(
  () => Object.values(liveProviderCounts.value).filter((v) => v !== null).length
)

const statusTitle = computed(() => {
  const p = searchProgress.value
  if (!p) return t('progress.fetching_all')
  if (p.phase === 'dedup') return t('progress.dedup')
  if (p.phase === 'geo') return t('progress.geo')
  if (p.phase === 'scoring') return t('progress.scoring')
  return t('progress.fetching_all')
})

watch(
  () => searchProgress.value,
  (p) => {
    if (!p || p.phase !== 'provider_done' || !p.provider) return
    if (lockTimer) clearTimeout(lockTimer)
    lockSeq.value += 1
    lockedProvider.value = { name: p.provider, count: p.provider_count }
    // Show lock-on pulse briefly, then chain back to scanning for the next API
    lockTimer = setTimeout(() => {
      lockedProvider.value = null
    }, 650)
  }
)

watch(loading, (val) => {
  if (!val) {
    if (lockTimer) clearTimeout(lockTimer)
    lockedProvider.value = null
  }
})

onBeforeUnmount(() => {
  if (lockTimer) clearTimeout(lockTimer)
})
</script>

<style scoped>
.rs-scan-card {
  width: 100%;
  max-width: 700px;
  min-height: 110px;
  margin: 0 auto;
  display: flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(135deg, #1f2937 0%, #2f3542 100%);
  border: 1px solid #4c566a;
  border-radius: 18px;
  padding: 0.9rem 1.25rem;
  box-shadow: 0 12px 28px rgba(17, 24, 39, 0.22);
  overflow: hidden;
}

.rs-scan-row {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 1.25rem;
}

.rs-scan-svg {
  width: 210px;
  height: 79px;
  flex-shrink: 0;
}

.rs-scan-info {
  width: 340px;
  max-width: 100%;
  min-height: 3.1rem;
  flex-shrink: 1;
  display: flex;
  flex-direction: column;
  justify-content: center;
}

.rs-scan-title {
  color: #f8fafc;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.rs-scan-sub {
  color: #cbd5e1;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.rs-layer {
  transition: opacity 0.2s ease;
  opacity: 1;
}

.rs-layer.is-hidden {
  opacity: 0;
}

.rs-lock-layer {
  opacity: 0;
  transition: opacity 0.2s ease;
}

.rs-lock-layer.is-locked {
  opacity: 1;
}

.rs-lock-case {
  transform-box: fill-box;
  transform-origin: center;
  transform: translate(0, 12px) scale(0.85);
  transition: transform 0.25s cubic-bezier(0.22, 1, 0.36, 1);
}

.rs-lock-layer.is-locked .rs-lock-case {
  transform: translate(0, 12px) scale(1);
}

.rs-lock-reticle {
  transform-box: fill-box;
  transform-origin: center;
  stroke: #facc15;
  transform: scale(1.35);
  transition: transform 0.25s cubic-bezier(0.22, 1, 0.36, 1), stroke 0.3s ease;
}

.rs-lock-layer.is-locked .rs-lock-reticle {
  transform: scale(1);
  stroke: #ffffff;
}

@media (max-width: 600px) {
  .rs-scan-row {
    flex-direction: column;
    gap: 0.65rem;
    text-align: center;
  }
  .rs-scan-info {
    width: 100%;
  }
}

.rs-scan-beam-loop {
  animation: rs-scan-sweep 1.2s ease-in-out infinite;
}

@keyframes rs-scan-sweep {
  0% { transform: translateX(-60px); opacity: 0; }
  20% { opacity: 0.26; }
  80% { opacity: 0.26; }
  100% { transform: translateX(490px); opacity: 0; }
}

.rs-loop-pass {
  animation: rs-loop-fly 1.15s linear infinite;
}

.rs-loop-2 {
  animation-delay: 0.57s;
}

@keyframes rs-loop-fly {
  0% { transform: translate(-90px, 86px) scale(0.85); opacity: 0; }
  15% { opacity: 0.9; }
  85% { opacity: 0.9; }
  100% { transform: translate(520px, 86px) scale(0.85); opacity: 0; }
}
</style>
