<template>
  <Transition name="rs-ai-fade">
    <div v-if="aiLoading" class="rs-ai-overlay" role="status" aria-live="polite">
      <!-- Flat-design meteor / comet shower -->
      <div class="rs-comets" aria-hidden="true">
        <span class="rs-comet c1"></span>
        <span class="rs-comet c2"></span>
        <span class="rs-comet c3"></span>
        <span class="rs-comet c4"></span>
        <span class="rs-comet c5"></span>
        <span class="rs-comet c6"></span>
      </div>

      <!-- Ambient twinkling stars -->
      <div class="rs-stars" aria-hidden="true">
        <span class="rs-star s1"></span>
        <span class="rs-star s2"></span>
        <span class="rs-star s3"></span>
        <span class="rs-star s4"></span>
        <span class="rs-star s5"></span>
        <span class="rs-star s6"></span>
        <span class="rs-star s7"></span>
        <span class="rs-star s8"></span>
      </div>

      <div class="rs-ai-center">
        <!-- Flat-design animated Wizard casting spells -->
        <svg
          class="rs-wizard-svg"
          viewBox="0 0 360 220"
          fill="none"
          xmlns="http://www.w3.org/2000/svg"
        >
          <!-- Glowing arcane floor ring -->
          <ellipse class="rs-magic-ring" cx="170" cy="194" rx="88" ry="14" fill="#6366f1" opacity="0.28" />
          <ellipse cx="170" cy="194" rx="64" ry="8" stroke="#a5b4fc" stroke-width="2" stroke-dasharray="10 8" class="rs-ring-spin" />

          <!-- Floating spell burst 1 (left) -->
          <g class="rs-spell rs-spell-1" transform="translate(56, 72)">
            <circle cx="0" cy="0" r="18" fill="#22d3ee" opacity="0.22" />
            <path d="M0 -14 L3 -3 L14 0 L3 3 L0 14 L-3 3 L-14 0 L-3 -3 Z" fill="#67e8f9" />
          </g>

          <!-- Floating spell burst 2 (top right) -->
          <g class="rs-spell rs-spell-2" transform="translate(292, 54)">
            <circle cx="0" cy="0" r="22" fill="#facc15" opacity="0.24" />
            <path d="M0 -16 L4 -4 L16 0 L4 4 L0 16 L-4 4 L-16 0 L-4 -4 Z" fill="#fde047" />
          </g>

          <!-- Floating spell burst 3 (mid right) -->
          <g class="rs-spell rs-spell-3" transform="translate(308, 128)">
            <circle cx="0" cy="0" r="15" fill="#10b981" opacity="0.26" />
            <path d="M0 -11 L3 -3 L11 0 L3 3 L0 11 L-3 3 L-11 0 L-3 -3 Z" fill="#6ee7b7" />
          </g>

          <!-- Arc spell beam from staff tip -->
          <path
            class="rs-beam"
            d="M226 66 Q268 40 292 54"
            stroke="#fde047"
            stroke-width="3.5"
            stroke-linecap="round"
            stroke-dasharray="6 8"
          />

          <!-- Wizard body (gentle bobbing animation) -->
          <g class="rs-wizard-body">
            <!-- Robe -->
            <path d="M126 190 L146 108 H194 L214 190 Z" fill="#4f46e5" />
            <path d="M158 108 H182 L174 190 H166 Z" fill="#312e81" />
            <!-- Gold sash -->
            <rect x="140" y="138" width="60" height="10" rx="5" fill="#facc15" />

            <!-- Shoulders & sleeves -->
            <path d="M146 112 L116 142 L128 152 L152 128 Z" fill="#4338ca" />
            <path d="M194 112 L228 118 L224 134 L190 128 Z" fill="#4338ca" />

            <!-- Head & beard -->
            <circle cx="170" cy="94" r="21" fill="#fde68a" />
            <path d="M150 96 C150 124 170 132 170 132 C170 132 190 124 190 96 C182 104 158 104 150 96 Z" fill="#f8fafc" />
            <!-- Eyes -->
            <circle cx="163" cy="91" r="2.6" fill="#1e293b" />
            <circle cx="177" cy="91" r="2.6" fill="#1e293b" />

            <!-- Pointed Wizard Hat -->
            <ellipse cx="170" cy="77" rx="34" ry="8" fill="#312e81" />
            <path d="M144 76 L174 20 L196 76 Z" fill="#4f46e5" />
            <path d="M148 72 H192 L188 64 H152 Z" fill="#facc15" />
            <!-- Mini star on hat -->
            <path d="M170 46 L172 51 L177 53 L172 55 L170 60 L168 55 L163 53 L168 51 Z" fill="#fde047" />

            <!-- Wooden Staff + glowing orb -->
            <g class="rs-staff">
              <rect x="220" y="66" width="8" height="128" rx="4" fill="#92400e" />
              <circle class="rs-orb-halo" cx="224" cy="60" r="18" fill="#38bdf8" opacity="0.35" />
              <circle class="rs-orb" cx="224" cy="60" r="10" fill="#22d3ee" />
              <circle cx="221" cy="57" r="3" fill="#ffffff" />
            </g>
          </g>
        </svg>

        <div class="rs-ai-title">{{ t('ai_loader.title') }}</div>
        <div class="rs-ai-step-wrap">
          <Transition name="rs-step-fade" mode="out-in">
            <div :key="stepIndex" class="rs-ai-step">
              {{ steps[stepIndex] }}
            </div>
          </Transition>
        </div>

        <div class="rs-ai-bar">
          <div class="rs-ai-bar-fill"></div>
        </div>
      </div>
    </div>
  </Transition>
</template>

<script setup lang="ts">
const { aiLoading } = useJobFinder()
const { t } = useI18n()

const steps = computed(() => [
  t('ai_loader.step_1'),
  t('ai_loader.step_2'),
  t('ai_loader.step_3'),
  t('ai_loader.step_4'),
  t('ai_loader.step_5'),
  t('ai_loader.step_6'),
])

const stepIndex = ref(0)
let stepTimer: ReturnType<typeof setInterval> | null = null

watch(
  aiLoading,
  (active) => {
    if (stepTimer) {
      clearInterval(stepTimer)
      stepTimer = null
    }
    if (active) {
      stepIndex.value = 0
      stepTimer = setInterval(() => {
        stepIndex.value = (stepIndex.value + 1) % steps.value.length
      }, 1700)
    }
  },
  { immediate: true }
)

onBeforeUnmount(() => {
  if (stepTimer) clearInterval(stepTimer)
})
</script>

<style scoped>
.rs-ai-overlay {
  position: fixed;
  inset: 0;
  z-index: 99990;
  display: flex;
  align-items: center;
  justify-content: center;
  background: radial-gradient(circle at 50% 42%, rgba(49, 46, 129, 0.94) 0%, rgba(15, 23, 42, 0.96) 100%);
  backdrop-filter: blur(6px);
  overflow: hidden;
}

.rs-ai-center {
  position: relative;
  z-index: 2;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  padding: 1.5rem;
  max-width: 92vw;
}

.rs-wizard-svg {
  width: min(360px, 84vw);
  height: auto;
  filter: drop-shadow(0 16px 32px rgba(0, 0, 0, 0.45));
}

.rs-ai-title {
  margin-top: 0.75rem;
  font-size: 1.4rem;
  font-weight: 800;
  color: #f8fafc;
  letter-spacing: 0.02em;
}

.rs-ai-step-wrap {
  min-height: 2rem;
  margin-top: 0.45rem;
  display: flex;
  align-items: center;
  justify-content: center;
}

.rs-ai-step {
  font-size: 0.95rem;
  font-weight: 600;
  color: #a5b4fc;
}

.rs-ai-bar {
  margin-top: 1.15rem;
  width: min(300px, 75vw);
  height: 7px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.14);
  overflow: hidden;
}

.rs-ai-bar-fill {
  width: 45%;
  height: 100%;
  border-radius: 999px;
  background: linear-gradient(90deg, #22d3ee, #6366f1, #facc15);
  animation: rs-bar-slide 1.35s ease-in-out infinite;
}

@keyframes rs-bar-slide {
  0% { transform: translateX(-110%); }
  100% { transform: translateX(240%); }
}

/* Wizard bobbing & spells */
.rs-wizard-body {
  animation: rs-float 2.4s ease-in-out infinite;
}

@keyframes rs-float {
  0%, 100% { transform: translateY(0); }
  50% { transform: translateY(-6px); }
}

.rs-orb-halo {
  transform-box: fill-box;
  transform-origin: center;
  animation: rs-orb-pulse 1.2s ease-in-out infinite;
}

@keyframes rs-orb-pulse {
  0%, 100% { transform: scale(0.85); opacity: 0.3; }
  50% { transform: scale(1.3); opacity: 0.6; }
}

.rs-beam {
  animation: rs-beam-dash 0.6s linear infinite;
}

@keyframes rs-beam-dash {
  to { stroke-dashoffset: -14; }
}

.rs-spell {
  transform-box: fill-box;
  transform-origin: center;
  animation: rs-spell-burst 2s ease-in-out infinite;
}

.rs-spell-1 { animation-delay: 0s; }
.rs-spell-2 { animation-delay: 0.65s; }
.rs-spell-3 { animation-delay: 1.3s; }

@keyframes rs-spell-burst {
  0%, 100% { transform: scale(0.55) rotate(0deg); opacity: 0.2; }
  50% { transform: scale(1.2) rotate(45deg); opacity: 1; }
}

.rs-ring-spin {
  animation: rs-dash-spin 2.2s linear infinite;
}

@keyframes rs-dash-spin {
  to { stroke-dashoffset: -36; }
}

/* Flat-design comet shower */
.rs-comets {
  position: absolute;
  inset: 0;
  pointer-events: none;
}

.rs-comet {
  position: absolute;
  width: 110px;
  height: 4px;
  border-radius: 999px;
  background: linear-gradient(90deg, rgba(255, 255, 255, 0), rgba(103, 232, 249, 0.9), #fde047);
  transform: rotate(32deg);
  opacity: 0;
  animation: rs-comet-fall 2.6s linear infinite;
}

.rs-comet.c1 { top: -8%; left: 6%; animation-delay: 0s; animation-duration: 2.3s; }
.rs-comet.c2 { top: -12%; left: 32%; animation-delay: 0.7s; animation-duration: 2.7s; }
.rs-comet.c3 { top: -6%; left: 58%; animation-delay: 0.3s; animation-duration: 2.1s; }
.rs-comet.c4 { top: -10%; left: 78%; animation-delay: 1.1s; animation-duration: 2.5s; }
.rs-comet.c5 { top: 15%; left: -10%; animation-delay: 1.5s; animation-duration: 2.8s; }
.rs-comet.c6 { top: 5%; left: 45%; animation-delay: 1.9s; animation-duration: 2.4s; }

@keyframes rs-comet-fall {
  0% { transform: translate(-80px, -80px) rotate(32deg); opacity: 0; }
  15% { opacity: 0.95; }
  80% { opacity: 0.85; }
  100% { transform: translate(420px, 340px) rotate(32deg); opacity: 0; }
}

/* Twinkling stars */
.rs-stars {
  position: absolute;
  inset: 0;
  pointer-events: none;
}

.rs-star {
  position: absolute;
  width: 6px;
  height: 6px;
  border-radius: 999px;
  background: #fde047;
  animation: rs-twinkle 1.8s ease-in-out infinite;
}

.rs-star.s1 { top: 14%; left: 16%; animation-delay: 0.1s; }
.rs-star.s2 { top: 22%; left: 82%; animation-delay: 0.5s; background: #67e8f9; }
.rs-star.s3 { top: 72%; left: 14%; animation-delay: 0.9s; background: #a5b4fc; }
.rs-star.s4 { top: 78%; left: 86%; animation-delay: 0.3s; }
.rs-star.s5 { top: 42%; left: 10%; animation-delay: 1.2s; background: #6ee7b7; }
.rs-star.s6 { top: 38%; left: 90%; animation-delay: 0.7s; background: #67e8f9; }
.rs-star.s7 { top: 12%; left: 52%; animation-delay: 1.4s; background: #a5b4fc; }
.rs-star.s8 { top: 86%; left: 48%; animation-delay: 0.2s; background: #6ee7b7; }

@keyframes rs-twinkle {
  0%, 100% { transform: scale(0.6); opacity: 0.25; }
  50% { transform: scale(1.3); opacity: 1; }
}

.rs-ai-fade-enter-active,
.rs-ai-fade-leave-active {
  transition: opacity 0.25s ease;
}

.rs-ai-fade-enter-from,
.rs-ai-fade-leave-to {
  opacity: 0;
}

.rs-step-fade-enter-active,
.rs-step-fade-leave-active {
  transition: opacity 0.22s ease, transform 0.22s ease;
}

.rs-step-fade-enter-from {
  opacity: 0;
  transform: translateY(6px);
}

.rs-step-fade-leave-to {
  opacity: 0;
  transform: translateY(-6px);
}
</style>
