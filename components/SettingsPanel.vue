<template>
  <div class="jf-settings-container" style="max-width: 960px; margin: 0 auto;">
    <!-- Catégorie 1 : Critères de recherche basiques (affiché par défaut, mais réductible) -->
    <div class="box p-4 mb-4">
      <div
        class="is-flex is-justify-content-space-between is-align-items-center"
        style="cursor: pointer;"
        @click="openSections.criteria = !openSections.criteria"
      >
        <h2 class="title is-5 mb-0">
          <b-icon icon="target" class="mr-2" type="is-primary" />
          Critères de recherche
        </h2>
        <div class="is-flex is-align-items-center" style="gap: 0.75rem;">
          <span class="is-size-7 has-text-weight-semibold" :class="savingCriteria ? 'has-text-info' : 'has-text-success'">
            <span v-if="savingCriteria">⏳ Sauvegarde...</span>
            <span v-else-if="criteriaSavedMsg">{{ criteriaSavedMsg }}</span>
            <span v-else class="has-text-grey">Sauvegarde auto</span>
          </span>
          <b-icon :icon="openSections.criteria ? 'chevron-up' : 'chevron-down'" />
        </div>
      </div>

      <div v-if="openSections.criteria && localCriteria" class="mt-4 pt-3" style="border-top: 1px solid #eef2f7;">
        <b-field
          label="Métier / Poste recherché (OU logique dans le titre)"
          message="Séparez plusieurs intitulés par une virgule ou 'ou' (ex: Développeur Rust, Lead Fullstack)"
        >
          <b-input v-model="localCriteria.job_title" placeholder="Ex: Développeur Fullstack, Rust Engineer" />
        </b-field>

        <b-field
          label="Mots-clés / Stack (OU logique dans le titre + texte intégral)"
          message="Séparés par des virgules — chaque terme trouvé sera surligné en jaune/orange"
        >
          <b-input v-model="keywordsText" placeholder="Rust, TypeScript, Nuxt, Kubernetes" />
        </b-field>

        <div class="columns">
          <div class="column is-4">
            <b-field label="Contrat">
              <b-select v-model="localCriteria.contract_type" expanded>
                <option value="both">💼 CDI &amp; Freelance</option>
                <option value="cdi">🏢 CDI uniquement</option>
                <option value="freelance">🚀 Freelance uniquement</option>
              </b-select>
            </b-field>
          </div>
          <div class="column is-4">
            <b-field label="Remote">
              <b-select v-model="localCriteria.remote_preference" expanded :disabled="localCriteria.any_remote">
                <option value="full_remote">🏠 Full Remote</option>
                <option value="hybrid">🔀 Hybride</option>
                <option value="onsite">📍 Sur site</option>
              </b-select>
            </b-field>
          </div>
          <div class="column is-4">
            <b-field label="Zone géo">
              <b-select v-model="localCriteria.geo_scope" expanded>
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
        </div>

        <b-field>
          <b-checkbox v-model="localCriteria.any_remote">
            🌍 Accepter tous les modes (Full Remote, Hybride ou Sur site)
          </b-checkbox>
        </b-field>

        <div class="columns">
          <div class="column is-6">
            <b-field label="Ville préférée (si Hybride ou Sur site)">
              <b-input v-model="localCriteria.city" placeholder="Paris, Lyon, Bordeaux..." :disabled="localCriteria.any_remote" />
            </b-field>
          </div>
          <div class="column is-6">
            <b-field label="Langue des résumés & coaching IA">
              <b-select v-model="localCriteria.preferred_language" expanded>
                <option value="fr">🇫🇷 Français</option>
                <option value="en">🇬🇧 English</option>
              </b-select>
            </b-field>
          </div>
        </div>

        <div class="columns">
          <div class="column is-3">
            <b-field label="Salaire CDI Min (€/an)">
              <b-input v-model.number="localCriteria.salary_min" type="number" placeholder="55000" />
            </b-field>
          </div>
          <div class="column is-3">
            <b-field label="Salaire CDI Max (€/an)">
              <b-input v-model.number="localCriteria.salary_max" type="number" placeholder="85000" />
            </b-field>
          </div>
          <div class="column is-3">
            <b-field label="TJM Min (€/j)">
              <b-input v-model.number="localCriteria.tjm_min" type="number" placeholder="550" />
            </b-field>
          </div>
          <div class="column is-3">
            <b-field label="TJM Max (€/j)">
              <b-input v-model.number="localCriteria.tjm_max" type="number" placeholder="850" />
            </b-field>
          </div>
        </div>
      </div>
    </div>

    <!-- Catégorie 2 : Profil candidat (CV) — collapsed par défaut -->
    <div class="box p-4 mb-4">
      <div
        class="is-flex is-justify-content-space-between is-align-items-center"
        style="cursor: pointer;"
        @click="openSections.profile = !openSections.profile"
      >
        <h2 class="title is-5 mb-0">
          <b-icon icon="account-card-outline" class="mr-2" type="is-info" />
          Profil candidat (CV)
        </h2>
        <div class="is-flex is-align-items-center" style="gap: 0.5rem;">
          <span v-if="localCriteria?.cv_text" class="tag is-success is-light is-small">
            Renseigné
          </span>
          <span v-else class="tag is-warning is-light is-small">À compléter</span>
          <b-icon :icon="openSections.profile ? 'chevron-up' : 'chevron-down'" />
        </div>
      </div>

      <div v-if="openSections.profile && localCriteria" class="mt-4 pt-3" style="border-top: 1px solid #eef2f7;">
        <b-field label="CV (import .pdf, .txt, .md, .html)">
          <div class="is-flex is-align-items-center is-flex-wrap-wrap" style="gap: 0.75rem;">
            <input type="file" accept=".txt,.md,.html,.htm,.pdf" @change="onCvFileSelected" />
            <span v-if="localCriteria.cv_filename" class="tag is-success is-light">
              {{ localCriteria.cv_filename }}
            </span>
          </div>
        </b-field>
        <p class="is-size-7 has-text-grey mb-2">
          Astuce : vous pouvez aussi exporter votre profil LinkedIn en PDF (« Plus » → « Enregistrer en PDF ») et l'importer ici.
        </p>

        <p v-if="cvImportMsg" class="is-size-7 mb-3" :class="cvImportOk ? 'has-text-success' : 'has-text-warning-dark'">
          {{ cvImportMsg }}
        </p>

        <b-field label="Texte du CV (sauvegarde auto 5 s)">
          <b-input
            v-model="localCriteria.cv_text"
            type="textarea"
            rows="7"
            placeholder="Importez votre CV PDF ou collez ici l'ensemble de votre parcours..."
          />
        </b-field>
      </div>
    </div>

    <!-- Catégorie 3 : Clés API — collapsed par défaut -->
    <div class="box p-4 mb-4">
      <div
        class="is-flex is-justify-content-space-between is-align-items-center"
        style="cursor: pointer;"
        @click="openSections.apis = !openSections.apis"
      >
        <h2 class="title is-5 mb-0">
          <b-icon icon="key-outline" class="mr-2" type="is-warning" />
          Clés API (Offres d'emploi)
        </h2>
        <div class="is-flex is-align-items-center" style="gap: 0.5rem;">
          <span class="is-size-7" :class="savingSettings ? 'has-text-info' : 'has-text-grey'">
            {{ savingSettings ? '⏳ Sauvegarde...' : settingsSavedMsg || 'Sauvegarde auto' }}
          </span>
          <b-icon :icon="openSections.apis ? 'chevron-up' : 'chevron-down'" />
        </div>
      </div>

      <div v-if="openSections.apis && localSettings" class="mt-4 pt-3" style="border-top: 1px solid #eef2f7;">
        <b-field label="France Travail — Client ID / Secret">
          <div class="columns is-variable is-2">
            <div class="column">
              <b-input v-model="localSettings.france_travail_client_id" placeholder="Client ID" />
            </div>
            <div class="column">
              <b-input v-model="localSettings.france_travail_client_secret" type="password" password-reveal placeholder="Client Secret" />
            </div>
          </div>
        </b-field>

        <b-field label="Adzuna API — App ID / App Key">
          <div class="columns is-variable is-2">
            <div class="column">
              <b-input v-model="localSettings.adzuna_app_id" placeholder="App ID" />
            </div>
            <div class="column">
              <b-input v-model="localSettings.adzuna_app_key" type="password" password-reveal placeholder="App Key" />
            </div>
          </div>
        </b-field>

        <div class="columns">
          <div class="column is-6">
            <b-field label="Google Jobs / JSearch (RapidAPI Key)">
              <b-input v-model="localSettings.rapidapi_key" type="password" password-reveal placeholder="X-RapidAPI-Key" />
            </b-field>
          </div>
          <div class="column is-6">
            <b-field label="TheirStack API Key">
              <b-input v-model="localSettings.theirstack_api_key" type="password" password-reveal placeholder="Bearer token" />
            </b-field>
          </div>
        </div>

        <b-field>
          <b-switch v-model="localSettings.use_demo_fallback">
            🧪 Activer les offres de démonstration si aucune API ne répond
          </b-switch>
        </b-field>
      </div>
    </div>

    <!-- Catégorie 4 : Nuage ATS (Greenhouse, Lever, Ashby) — collapsed par défaut -->
    <div class="box p-4 mb-4">
      <div
        class="is-flex is-justify-content-space-between is-align-items-center"
        style="cursor: pointer;"
        @click="openSections.ats = !openSections.ats"
      >
        <h2 class="title is-5 mb-0">
          <b-icon icon="cloud-outline" class="mr-2" type="is-success" />
          Nuage de boards ATS (Greenhouse, Lever, Ashby)
        </h2>
        <b-icon :icon="openSections.ats ? 'chevron-up' : 'chevron-down'" />
      </div>

      <div v-if="openSections.ats && localSettings" class="mt-4 pt-3" style="border-top: 1px solid #eef2f7;">
        <div class="mb-4">
          <label class="label is-small">Greenhouse Boards (cliquez pour sélectionner)</label>
          <div v-if="atsPresets" class="jf-tag-cloud mb-2">
            <span
              v-for="slug in mergeCloud(atsPresets.greenhouse, localSettings.greenhouse_boards)"
              :key="slug"
              class="tag is-medium is-rounded jf-cloud-pill"
              :class="isSelected(localSettings.greenhouse_boards, slug) ? 'is-success' : 'is-light'"
              @click="toggleAts(localSettings.greenhouse_boards, slug)"
            >
              {{ isSelected(localSettings.greenhouse_boards, slug) ? '✓ ' : '+ ' }}{{ slug }}
            </span>
          </div>
          <b-input v-model="greenhouseText" size="is-small" placeholder="Ajouter manuellement (ex: alan, stripe)" />
        </div>

        <div class="mb-4">
          <label class="label is-small">Lever Companies (cliquez pour sélectionner)</label>
          <div v-if="atsPresets" class="jf-tag-cloud mb-2">
            <span
              v-for="slug in mergeCloud(atsPresets.lever, localSettings.lever_companies)"
              :key="slug"
              class="tag is-medium is-rounded jf-cloud-pill"
              :class="isSelected(localSettings.lever_companies, slug) ? 'is-info' : 'is-light'"
              @click="toggleAts(localSettings.lever_companies, slug)"
            >
              {{ isSelected(localSettings.lever_companies, slug) ? '✓ ' : '+ ' }}{{ slug }}
            </span>
          </div>
          <b-input v-model="leverText" size="is-small" placeholder="Ajouter manuellement (ex: mistral, ledger)" />
        </div>

        <div>
          <label class="label is-small">Ashby Boards (cliquez pour sélectionner)</label>
          <div v-if="atsPresets" class="jf-tag-cloud mb-2">
            <span
              v-for="slug in mergeCloud(atsPresets.ashby, localSettings.ashby_boards)"
              :key="slug"
              class="tag is-medium is-rounded jf-cloud-pill"
              :class="isSelected(localSettings.ashby_boards, slug) ? 'is-primary' : 'is-light'"
              @click="toggleAts(localSettings.ashby_boards, slug)"
            >
              {{ isSelected(localSettings.ashby_boards, slug) ? '✓ ' : '+ ' }}{{ slug }}
            </span>
          </div>
          <b-input v-model="ashbyText" size="is-small" placeholder="Ajouter manuellement (ex: linear, vercel)" />
        </div>
      </div>
    </div>

    <!-- Catégorie 5 : Moteur IA & clés par provider — collapsed par défaut -->
    <div class="box p-4 mb-4">
      <div
        class="is-flex is-justify-content-space-between is-align-items-center"
        style="cursor: pointer;"
        @click="openSections.ai = !openSections.ai"
      >
        <h2 class="title is-5 mb-0">
          <b-icon icon="robot-outline" class="mr-2" type="is-primary" />
          Moteur IA &amp; clés par provider
        </h2>
        <div class="is-flex is-align-items-center" style="gap: 0.5rem;">
          <span v-if="localSettings" class="tag is-primary is-light is-small">
            {{ localSettings.ai_provider }}
          </span>
          <b-icon :icon="openSections.ai ? 'chevron-up' : 'chevron-down'" />
        </div>
      </div>

      <div v-if="openSections.ai && localSettings" class="mt-4 pt-3" style="border-top: 1px solid #eef2f7;">
        <div class="columns">
          <div class="column is-4">
            <b-field label="Provider IA">
              <b-select v-model="localSettings.ai_provider" expanded>
                <option value="pollinations">✨ Pollinations AI (Gratuit sans clé)</option>
                <option value="groq">⚡ Groq Free Tier (Llama 3.3 70B)</option>
                <option value="gemini">🌟 Google Gemini Free Tier</option>
                <option value="ollama">🖥️ Ollama (Local 100% gratuit)</option>
                <option value="openai">🔑 OpenAI / Compatible</option>
                <option value="none">⚙️ Heuristique locale Rust</option>
              </b-select>
            </b-field>
          </div>
          <div class="column is-4">
            <b-field label="Modèle IA">
              <div class="is-flex is-flex-direction-column" style="gap: 0.4rem;">
                <b-select
                  v-model="selectedModelOption"
                  expanded
                  :disabled="localSettings.ai_provider === 'none'"
                >
                  <option
                    v-for="opt in activeModelOptions"
                    :key="opt.value"
                    :value="opt.value"
                  >
                    {{ opt.label }}
                  </option>
                  <option v-if="localSettings.ai_provider !== 'none'" value="__custom__">
                    Autre modèle personnalisé...
                  </option>
                </b-select>
                <b-input
                  v-if="showCustomModelInput && localSettings.ai_provider !== 'none'"
                  v-model="activeAiModel"
                  size="is-small"
                  placeholder="Nom exact du modèle"
                />
              </div>
            </b-field>
          </div>
          <div class="column is-4">
            <b-field :label="aiKeyLabel">
              <b-input
                v-model="activeAiKey"
                type="password"
                password-reveal
                :disabled="!aiKeyEnabled"
                :placeholder="aiKeyPlaceholder"
              />
            </b-field>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { AiProviderConfig, ApiSettings, UserCriteria } from '~/composables/useJobFinder'

const {
  criteria,
  settings,
  atsPresets,
  saveUserCriteria,
  saveUserSettings,
  extractCvText,
} = useJobFinder()

// Seuls les critères de recherche basiques sont dépliés par défaut (et réductibles)
const openSections = reactive({
  criteria: true,
  profile: false,
  apis: false,
  ats: false,
  ai: false,
})

const localCriteria = ref<UserCriteria | null>(null)
const localSettings = ref<ApiSettings | null>(null)

const keywordsText = ref('')
const greenhouseText = ref('')
const leverText = ref('')
const ashbyText = ref('')

const cvImportMsg = ref('')
const cvImportOk = ref(false)

const savingCriteria = ref(false)
const criteriaSavedMsg = ref('')
const isHydratingCriteria = ref(false)
const savingSettings = ref(false)
const settingsSavedMsg = ref('')
const isHydratingSettings = ref(false)

const defaultModels: Record<string, string> = {
  pollinations: 'openai-fast',
  groq: 'llama-3.3-70b-versatile',
  gemini: 'gemini-3.5-flash-lite',
  openai: 'gpt-4o-mini',
  ollama: 'llama3.2',
  none: '',
}

function ensureProviderConfig(provider: string): AiProviderConfig {
  if (!localSettings.value) {
    return { api_key: '', model: defaultModels[provider] || '', base_url: '' }
  }
  if (!localSettings.value.ai_configs) {
    localSettings.value.ai_configs = {}
  }
  if (!localSettings.value.ai_configs[provider]) {
    localSettings.value.ai_configs[provider] = {
      api_key: localSettings.value.ai_provider === provider ? localSettings.value.ai_api_key || '' : '',
      model:
        localSettings.value.ai_provider === provider && localSettings.value.ai_model
          ? localSettings.value.ai_model
          : defaultModels[provider] || '',
      base_url: '',
    }
  }
  return localSettings.value.ai_configs[provider]
}

const activeAiModel = computed({
  get: () => {
    const p = localSettings.value?.ai_provider || 'none'
    if (p === 'none') return ''
    return ensureProviderConfig(p).model
  },
  set: (val: string) => {
    if (!localSettings.value) return
    const p = localSettings.value.ai_provider
    ensureProviderConfig(p).model = val
    localSettings.value.ai_model = val
  },
})

const activeAiKey = computed({
  get: () => {
    const p = localSettings.value?.ai_provider || 'none'
    if (p === 'none' || p === 'ollama') return ''
    return ensureProviderConfig(p).api_key
  },
  set: (val: string) => {
    if (!localSettings.value) return
    const p = localSettings.value.ai_provider
    ensureProviderConfig(p).api_key = val
    localSettings.value.ai_api_key = val
  },
})

const providerModelOptions: Record<string, { value: string; label: string }[]> = {
  pollinations: [
    { value: 'openai-fast', label: 'openai-fast (Gratuit recommandé)' },
    { value: 'openai', label: 'openai' },
    { value: 'mistral', label: 'mistral' },
  ],
  groq: [
    { value: 'llama-3.3-70b-versatile', label: 'llama-3.3-70b-versatile (Recommandé)' },
    { value: 'llama-3.1-8b-instant', label: 'llama-3.1-8b-instant (Ultra rapide)' },
    { value: 'gemma2-9b-it', label: 'gemma2-9b-it' },
    { value: 'mixtral-8x7b-32768', label: 'mixtral-8x7b-32768' },
  ],
  gemini: [
    { value: 'gemini-3.5-flash-lite', label: 'gemini-3.5-flash-lite (Free Tier recommandé)' },
    { value: 'gemini-3.1-flash-lite', label: 'gemini-3.1-flash-lite (Fallback rapide)' },
    { value: 'gemini-flash-lite-latest', label: 'gemini-flash-lite-latest (Alias toujours à jour)' },
    { value: 'gemini-flash-latest', label: 'gemini-flash-latest' },
    { value: 'gemini-pro-latest', label: 'gemini-pro-latest' },
  ],
  ollama: [
    { value: 'llama3.2', label: 'llama3.2 (Local recommandé)' },
    { value: 'mistral', label: 'mistral' },
    { value: 'qwen2.5', label: 'qwen2.5' },
    { value: 'gemma3', label: 'gemma3' },
  ],
  openai: [
    { value: 'gpt-4o-mini', label: 'gpt-4o-mini (Économique)' },
    { value: 'gpt-4.1-mini', label: 'gpt-4.1-mini' },
    { value: 'gpt-4o', label: 'gpt-4o' },
    { value: 'gpt-4.1', label: 'gpt-4.1' },
  ],
  none: [],
}

const activeModelOptions = computed(() => {
  const p = localSettings.value?.ai_provider || 'none'
  return providerModelOptions[p] || []
})

const customModePerProvider = reactive<Record<string, boolean>>({})

const showCustomModelInput = computed(() => {
  const p = localSettings.value?.ai_provider || 'none'
  if (p === 'none') return false
  if (customModePerProvider[p]) return true
  const current = activeAiModel.value
  return Boolean(current && !activeModelOptions.value.some((o) => o.value === current))
})

const selectedModelOption = computed({
  get: () => {
    const p = localSettings.value?.ai_provider || 'none'
    if (p === 'none') return ''
    if (showCustomModelInput.value) return '__custom__'
    return activeAiModel.value || defaultModels[p] || ''
  },
  set: (val: string) => {
    const p = localSettings.value?.ai_provider || 'none'
    if (p === 'none') return
    if (val === '__custom__') {
      customModePerProvider[p] = true
      return
    }
    customModePerProvider[p] = false
    activeAiModel.value = val
  },
})

const aiKeyEnabled = computed(() => {
  const p = localSettings.value?.ai_provider || 'none'
  return !['none', 'ollama'].includes(p)
})

const aiKeyLabel = computed(() => {
  const p = localSettings.value?.ai_provider || 'none'
  if (p === 'pollinations') return 'Clé API IA (optionnelle)'
  if (!aiKeyEnabled.value) return 'Clé API IA (non requise)'
  return 'Clé API IA'
})

const aiKeyPlaceholder = computed(() => {
  const p = localSettings.value?.ai_provider || 'none'
  if (p === 'pollinations') return 'Clé Pollinations (optionnelle)'
  if (!aiKeyEnabled.value) return 'Non requise'
  return 'AIza... / gsk_... / sk-...'
})

watch(
  criteria,
  (val) => {
    if (val) {
      isHydratingCriteria.value = true
      localCriteria.value = JSON.parse(JSON.stringify(val))
      keywordsText.value = val.keywords.join(', ')
      nextTick(() => {
        isHydratingCriteria.value = false
      })
    }
  },
  { immediate: true }
)

watch(
  settings,
  (val) => {
    if (val) {
      isHydratingSettings.value = true
      localSettings.value = JSON.parse(JSON.stringify(val))
      greenhouseText.value = val.greenhouse_boards.join(', ')
      leverText.value = val.lever_companies.join(', ')
      ashbyText.value = val.ashby_boards.join(', ')
      nextTick(() => {
        isHydratingSettings.value = false
      })
    }
  },
  { immediate: true }
)

async function onCvFileSelected(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file || !localCriteria.value) return
  cvImportMsg.value = ''
  try {
    const buf = await file.arrayBuffer()
    const bytes = Array.from(new Uint8Array(buf))
    const text = await extractCvText(file.name, bytes)
    localCriteria.value.cv_filename = file.name
    localCriteria.value.cv_text = text
    cvImportOk.value = true
    cvImportMsg.value = `CV "${file.name}" extrait (${text.length} caractères) — matching des 10 premières offres relancé.`
    scheduleAutoSaveCriteria(true, 400)
  } catch (e: any) {
    cvImportOk.value = false
    cvImportMsg.value = String(e)
  }
}

let autoSaveTimer: ReturnType<typeof setTimeout> | null = null
let pendingRegenTop10 = false
function scheduleAutoSaveCriteria(regenerateTop10 = false, delayMs = 1200) {
  if (isHydratingCriteria.value || !localCriteria.value) return
  if (regenerateTop10) pendingRegenTop10 = true
  if (autoSaveTimer) clearTimeout(autoSaveTimer)
  criteriaSavedMsg.value = delayMs >= 5000 ? `Sauvegarde auto dans ${Math.round(delayMs / 1000)} s...` : ''
  autoSaveTimer = setTimeout(async () => {
    if (!localCriteria.value) return
    const regen = pendingRegenTop10
    pendingRegenTop10 = false
    savingCriteria.value = true
    criteriaSavedMsg.value = ''
    try {
      const payload: UserCriteria = {
        ...localCriteria.value,
        keywords: splitCsv(keywordsText.value),
      }
      await saveUserCriteria(payload, regen)
      criteriaSavedMsg.value = regen ? 'Profil sauvegardé & top 10 régénéré' : '✓ Sauvegardé'
    } finally {
      savingCriteria.value = false
    }
  }, delayMs)
}

watch(
  () => localCriteria.value?.cv_text,
  () => scheduleAutoSaveCriteria(false, 5000)
)
watch(
  () => ({
    job_title: localCriteria.value?.job_title,
    remote_preference: localCriteria.value?.remote_preference,
    any_remote: localCriteria.value?.any_remote,
    geo_scope: localCriteria.value?.geo_scope,
    preferred_language: localCriteria.value?.preferred_language,
    contract_type: localCriteria.value?.contract_type,
    salary_min: localCriteria.value?.salary_min,
    salary_max: localCriteria.value?.salary_max,
    tjm_min: localCriteria.value?.tjm_min,
    tjm_max: localCriteria.value?.tjm_max,
    city: localCriteria.value?.city,
    cv_filename: localCriteria.value?.cv_filename,
  }),
  () => scheduleAutoSaveCriteria(false, 1200),
  { deep: true }
)
watch(keywordsText, () => scheduleAutoSaveCriteria(false, 1200))

function splitCsv(text: string): string[] {
  return [...new Set(text.split(',').map((s) => s.trim()).filter(Boolean))]
}

function mergeCloud(presets: string[], selected: string[]): string[] {
  return [...new Set([...presets, ...selected])]
}

function isSelected(list: string[], slug: string): boolean {
  return list.includes(slug)
}

function toggleAts(list: string[], slug: string) {
  const idx = list.indexOf(slug)
  if (idx >= 0) {
    list.splice(idx, 1)
  } else {
    list.push(slug)
  }
  if (localSettings.value) {
    greenhouseText.value = localSettings.value.greenhouse_boards.join(', ')
    leverText.value = localSettings.value.lever_companies.join(', ')
    ashbyText.value = localSettings.value.ashby_boards.join(', ')
  }
}

let autoSaveSettingsTimer: ReturnType<typeof setTimeout> | null = null
function scheduleAutoSaveSettings() {
  if (isHydratingSettings.value || !localSettings.value) return
  if (autoSaveSettingsTimer) clearTimeout(autoSaveSettingsTimer)
  autoSaveSettingsTimer = setTimeout(async () => {
    if (!localSettings.value) return
    savingSettings.value = true
    settingsSavedMsg.value = ''
    try {
      const payload: ApiSettings = {
        ...localSettings.value,
        ai_model: activeAiModel.value,
        ai_api_key: activeAiKey.value,
        greenhouse_boards: splitCsv(greenhouseText.value),
        lever_companies: splitCsv(leverText.value),
        ashby_boards: splitCsv(ashbyText.value),
      }
      await saveUserSettings(payload)
      settingsSavedMsg.value = '✓ Sauvegardé'
    } finally {
      savingSettings.value = false
    }
  }, 400)
}

watch(localSettings, scheduleAutoSaveSettings, { deep: true })
watch([greenhouseText, leverText, ashbyText], scheduleAutoSaveSettings)
</script>
