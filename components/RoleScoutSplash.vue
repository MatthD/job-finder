<template>
  <Transition name="rs-splash-fade">
    <div v-if="visible" class="rs-splash" role="status" aria-label="RoleScout">
      <div class="rs-splash-inner">
        <!-- Large animated DBZ-inspired flat Scouter visor -->
        <svg
          class="rs-scouter-svg"
          viewBox="0 0 640 240"
          fill="none"
          xmlns="http://www.w3.org/2000/svg"
        >
          <defs>
            <linearGradient id="rs-visor-bg" x1="0" y1="0" x2="1" y2="0">
              <stop offset="0%" stop-color="#0ea5e9" stop-opacity="0.88" />
              <stop offset="72%" stop-color="#10b981" stop-opacity="0.88" />
              <stop offset="72%" stop-color="#ef4444" stop-opacity="0.9" />
              <stop offset="100%" stop-color="#dc2626" stop-opacity="0.9" />
            </linearGradient>
            <clipPath id="rs-lens-clip">
              <rect x="26" y="34" width="486" height="172" rx="34" />
            </clipPath>
          </defs>

          <!-- Metallic outer bezel -->
          <rect x="14" y="22" width="510" height="196" rx="44" fill="#cbd5e1" stroke="#94a3b8" stroke-width="4" />

          <!-- Translucent 75% cyan-emerald / 25% red visor lens -->
          <rect x="26" y="34" width="486" height="172" rx="34" fill="url(#rs-visor-bg)" />

          <!-- Inner animated clip region -->
          <g clip-path="url(#rs-lens-clip)">
            <!-- Subtle horizontal HUD scanlines -->
            <g opacity="0.14" stroke="#ffffff" stroke-width="1.5">
              <line x1="26" y1="74" x2="512" y2="74" />
              <line x1="26" y1="120" x2="512" y2="120" />
              <line x1="26" y1="166" x2="512" y2="166" />
            </g>

            <!-- Sweeping radar scan beam -->
            <rect class="rs-scan-beam" x="26" y="34" width="54" height="172" fill="#ffffff" opacity="0.24" />

            <!-- Passing briefcases searching for the right role (0.2s -> 1.15s) -->
            <g class="rs-briefcase-pass rs-pass-1" transform="translate(0, 86)">
              <rect x="0" y="16" width="68" height="48" rx="8" fill="#ffffff" opacity="0.7" />
              <path d="M22 16 V10 C22 6 25 4 29 4 H39 C43 4 46 6 46 10 V16" stroke="#ffffff" stroke-width="6" fill="none" opacity="0.7" />
            </g>
            <g class="rs-briefcase-pass rs-pass-2" transform="translate(0, 86)">
              <rect x="0" y="16" width="68" height="48" rx="8" fill="#ffffff" opacity="0.82" />
              <path d="M22 16 V10 C22 6 25 4 29 4 H39 C43 4 46 6 46 10 V16" stroke="#ffffff" stroke-width="6" fill="none" opacity="0.82" />
            </g>
            <g class="rs-briefcase-pass rs-pass-3" transform="translate(0, 86)">
              <rect x="0" y="16" width="68" height="48" rx="8" fill="#ffffff" opacity="0.9" />
              <path d="M22 16 V10 C22 6 25 4 29 4 H39 C43 4 46 6 46 10 V16" stroke="#ffffff" stroke-width="6" fill="none" opacity="0.9" />
            </g>

            <!-- Final locked briefcase (appears and locks at ~1.1s on the left/center-left of the green-blue zone) -->
            <g class="rs-locked-target" transform="translate(154, 72)">
              <g class="rs-locked-briefcase" transform="translate(0, 12)">
                <rect x="14" y="18" width="84" height="58" rx="10" fill="#ffffff" />
                <path d="M40 18 V10 C40 6 44 3 49 3 H63 C68 3 72 6 72 10 V18" stroke="#ffffff" stroke-width="7" fill="none" />
                <rect x="48" y="42" width="16" height="10" rx="3" fill="#0ea5e9" />
              </g>

              <!-- Targeting reticle corners snapping tight around the briefcase -->
              <g class="rs-reticle" stroke="#ffffff" stroke-width="8" stroke-linecap="round" stroke-linejoin="round" fill="none">
                <path d="M-8 22 V-4 H20" />
                <path d="M92 -4 H120 V22" />
                <path d="M-8 78 V104 H20" />
                <path d="M92 104 H120 V78" />
              </g>
            </g>

            <!-- Subtle vertical divider pulse between 75% cyan/green and 25% red -->
            <line x1="376" y1="34" x2="376" y2="206" stroke="#ffffff" stroke-width="2" opacity="0.25" />
          </g>

          <!-- Flat metallic scouter earpiece on the right -->
          <rect x="518" y="72" width="32" height="96" rx="6" fill="#cbd5e1" />
          <rect x="546" y="12" width="24" height="216" rx="8" fill="#94a3b8" />
          <path d="M566 28 H598 L624 58 V182 L598 212 H566 Z" fill="#cbd5e1" stroke="#64748b" stroke-width="4" />
          <rect x="582" y="74" width="26" height="92" rx="6" fill="#475569" />
        </svg>

        <div class="rs-splash-brand">RoleScout</div>
        <div class="rs-splash-tagline">{{ t('app.tagline') }}</div>
        <div class="rs-splash-dots">
          <span></span>
          <span></span>
          <span></span>
        </div>
      </div>
    </div>
  </Transition>
</template>

<script setup lang="ts">
const { t } = useI18n()
const visible = ref(true)

onMounted(() => {
  setTimeout(() => {
    visible.value = false
  }, 4000)
})
</script>

<style scoped>
.rs-splash {
  position: fixed;
  inset: 0;
  z-index: 99999;
  display: flex;
  align-items: center;
  justify-content: center;
  background: radial-gradient(circle at center, #1f2937 0%, #111827 100%);
}

.rs-splash-inner {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1.25rem;
  padding: 1.5rem;
  max-width: 92vw;
}

.rs-scouter-svg {
  width: min(460px, 84vw);
  height: auto;
  filter: drop-shadow(0 18px 36px rgba(0, 0, 0, 0.45));
}

.rs-splash-brand {
  font-size: 2rem;
  font-weight: 900;
  letter-spacing: 0.06em;
  color: #f8fafc;
}

.rs-splash-tagline {
  font-size: 1.1rem;
  font-weight: 600;
  color: #cbd5e1;
  margin-top: -0.6rem;
  text-align: center;
}

.rs-splash-dots {
  display: flex;
  gap: 0.45rem;
}

.rs-splash-dots span {
  width: 9px;
  height: 9px;
  border-radius: 999px;
  background: #10b981;
  animation: rs-dot-pulse 0.8s ease-in-out infinite;
}

.rs-splash-dots span:nth-child(2) {
  background: #0ea5e9;
  animation-delay: 0.15s;
}

.rs-splash-dots span:nth-child(3) {
  background: #ef4444;
  animation-delay: 0.3s;
}

/* Sweep scan beam */
.rs-scan-beam {
  animation: rs-sweep 1.1s ease-in-out forwards;
}

@keyframes rs-sweep {
  0% { transform: translateX(-60px); opacity: 0; }
  20% { opacity: 0.28; }
  50% { transform: translateX(460px); opacity: 0.28; }
  85% { transform: translateX(120px); opacity: 0.2; }
  100% { transform: translateX(120px); opacity: 0; }
}

/* Briefcases flying past while searching */
.rs-briefcase-pass {
  opacity: 0;
}

.rs-pass-1 {
  animation: rs-fly-across 0.55s cubic-bezier(0.25, 0.46, 0.45, 0.94) 0.15s forwards;
}

.rs-pass-2 {
  animation: rs-fly-across 0.5s cubic-bezier(0.25, 0.46, 0.45, 0.94) 0.48s forwards;
}

.rs-pass-3 {
  animation: rs-fly-across 0.48s cubic-bezier(0.25, 0.46, 0.45, 0.94) 0.78s forwards;
}

@keyframes rs-fly-across {
  0% { transform: translate(-90px, 86px) scale(0.85); opacity: 0; }
  25% { opacity: 0.9; }
  75% { opacity: 0.9; }
  100% { transform: translate(520px, 86px) scale(0.85); opacity: 0; }
}

/* Final locked briefcase + snapping reticle */
.rs-locked-briefcase {
  transform-box: fill-box;
  transform-origin: center;
  opacity: 0;
  animation: rs-briefcase-lock 0.45s cubic-bezier(0.22, 1, 0.36, 1) 1.05s forwards;
}

.rs-reticle {
  transform-box: fill-box;
  transform-origin: center;
  opacity: 0;
  animation: rs-reticle-snap 0.55s cubic-bezier(0.22, 1, 0.36, 1) 1.08s forwards;
}

@keyframes rs-briefcase-lock {
  0% { opacity: 0; transform: translate(0, 12px) scale(0.5); }
  65% { opacity: 1; transform: translate(0, 12px) scale(1.08); }
  100% { opacity: 1; transform: translate(0, 12px) scale(1); }
}

@keyframes rs-reticle-snap {
  0% { opacity: 0; transform: scale(1.85); stroke: #facc15; }
  55% { opacity: 1; transform: scale(0.92); stroke: #facc15; }
  80% { opacity: 1; transform: scale(1.04); stroke: #ffffff; }
  100% { opacity: 1; transform: scale(1); stroke: #ffffff; }
}

@keyframes rs-dot-pulse {
  0%, 100% { transform: scale(0.75); opacity: 0.5; }
  50% { transform: scale(1.15); opacity: 1; }
}

.rs-splash-fade-leave-active {
  transition: opacity 0.35s ease;
}

.rs-splash-fade-leave-to {
  opacity: 0;
}
</style>
