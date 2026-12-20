<template>
  <div class="columns is-variable is-5">
    <!-- User Matching Criteria -->
    <div class="column is-6-desktop is-12-mobile">
      <div class="box p-5">
        <h2 class="title is-5 mb-4">
          <b-icon icon="target" class="mr-2" type="is-primary" />
          Critères de recherche & Matching IA
        </h2>

        <div v-if="localCriteria">
          <b-field label="Métier / Poste recherché">
            <b-input v-model="localCriteria.job_title" placeholder="Ex: Développeur Rust / Fullstack" />
          </b-field>

          <b-field label="Mots-clés / Stack (séparés par des virgules)">
            <b-input v-model="keywordsText" placeholder="Rust, TypeScript, Nuxt, Kubernetes" />
          </b-field>

          <div class="columns">
            <div class="column is-6">
              <b-field label="Contrat recherché">
                <b-select v-model="localCriteria.contract_type" expanded>
                  <option value="both">CDI & Freelance</option>
                  <option value="cdi">CDI uniquement</option>
                  <option value="freelance">Freelance uniquement</option>
                </b-select>
              </b-field>
            </div>

            <div class="column is-6">
              <b-field label="Politique Remote">
                <b-select v-model="localCriteria.remote_preference" expanded>
                  <option value="full_remote">Full Remote</option>
                  <option value="hybrid">Hybride</option>
                  <option value="onsite">Sur site</option>
                </b-select>
              </b-field>
            </div>
          </div>

          <b-field>
            <b-checkbox v-model="localCriteria.any_remote">
              Accepter tous les modes (Full Remote, Hybride ou Sur site)
            </b-checkbox>
          </b-field>

          <b-field label="Ville préférée (si Hybride ou Sur site)">
            <b-input v-model="localCriteria.city" placeholder="Paris, Lyon, Bordeaux..." />
          </b-field>

          <div class="columns">
            <div class="column is-6">
              <b-field label="Salaire CDI Min (€ brut/an)">
                <b-input v-model.number="localCriteria.salary_min" type="number" placeholder="55000" />
              </b-field>
            </div>
            <div class="column is-6">
              <b-field label="Salaire CDI Max (€ brut/an)">
                <b-input v-model.number="localCriteria.salary_max" type="number" placeholder="85000" />
              </b-field>
            </div>
          </div>

          <div class="columns">
            <div class="column is-6">
              <b-field label="TJM Freelance Min (€/j)">
                <b-input v-model.number="localCriteria.tjm_min" type="number" placeholder="550" />
              </b-field>
            </div>
            <div class="column is-6">
              <b-field label="TJM Freelance Max (€/j)">
                <b-input v-model.number="localCriteria.tjm_max" type="number" placeholder="850" />
              </b-field>
            </div>
          </div>

          <b-button type="is-primary" icon-left="content-save" :loading="savingCriteria" @click="onSaveCriteria">
            Enregistrer mes critères & Recalculer les %
          </b-button>
          <span v-if="criteriaSavedMsg" class="ml-3 has-text-success is-size-7 has-text-weight-semibold">
            {{ criteriaSavedMsg }}
          </span>
        </div>
      </div>
    </div>

    <!-- APIs & AI Provider Settings -->
    <div class="column is-6-desktop is-12-mobile">
      <div class="box p-5">
        <h2 class="title is-5 mb-4">
          <b-icon icon="api" class="mr-2" type="is-info" />
          Sources API (7) & Moteur IA
        </h2>

        <div v-if="localSettings">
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
              <b-field label="Google Jobs (RapidAPI Key)">
                <b-input v-model="localSettings.rapidapi_key" type="password" password-reveal placeholder="X-RapidAPI-Key" />
              </b-field>
            </div>
            <div class="column is-6">
              <b-field label="TheirStack API Key">
                <b-input v-model="localSettings.theirstack_api_key" type="password" password-reveal placeholder="Bearer token" />
              </b-field>
            </div>
          </div>

          <b-field label="Greenhouse Boards (slugs séparés par virgule)">
            <b-input v-model="greenhouseText" placeholder="alan, datadog, stripe" />
          </b-field>

          <b-field label="Lever Companies (slugs séparés par virgule)">
            <b-input v-model="leverText" placeholder="mistral, ledger" />
          </b-field>

          <b-field label="Ashby Boards (slugs séparés par virgule)">
            <b-input v-model="ashbyText" placeholder="linear, ramp" />
          </b-field>

          <hr />

          <div class="columns">
            <div class="column is-4">
              <b-field label="Provider IA">
                <b-select v-model="localSettings.ai_provider" expanded>
                  <option value="none">Local (Heuristique Rust)</option>
                  <option value="gemini">Google Gemini</option>
                  <option value="openai">OpenAI / Compatible</option>
                  <option value="ollama">Ollama (Local)</option>
                </b-select>
              </b-field>
            </div>
            <div class="column is-4">
              <b-field label="Modèle IA">
                <b-input v-model="localSettings.ai_model" placeholder="gemini-2.5-flash" />
              </b-field>
            </div>
            <div class="column is-4">
              <b-field label="Clé API IA">
                <b-input v-model="localSettings.ai_api_key" type="password" password-reveal placeholder="AIza... / sk-..." />
              </b-field>
            </div>
          </div>

          <b-field>
            <b-switch v-model="localSettings.use_demo_fallback">
              Activer les offres de démonstration si aucune API ne répond
            </b-switch>
          </b-field>

          <b-button type="is-info" icon-left="content-save" :loading="savingSettings" @click="onSaveSettings">
            Sauvegarder les clés API
          </b-button>
          <span v-if="settingsSavedMsg" class="ml-3 has-text-success is-size-7 has-text-weight-semibold">
            {{ settingsSavedMsg }}
          </span>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { ApiSettings, UserCriteria } from '~/composables/useJobFinder'

const { criteria, settings, saveUserCriteria, saveUserSettings } = useJobFinder()

const localCriteria = ref<UserCriteria | null>(null)
const localSettings = ref<ApiSettings | null>(null)

const keywordsText = ref('')
const greenhouseText = ref('')
const leverText = ref('')
const ashbyText = ref('')

watch(
  criteria,
  (val) => {
    if (val) {
      localCriteria.value = JSON.parse(JSON.stringify(val))
      keywordsText.value = val.keywords.join(', ')
    }
  },
  { immediate: true }
)

watch(
  settings,
  (val) => {
    if (val) {
      localSettings.value = JSON.parse(JSON.stringify(val))
      greenhouseText.value = val.greenhouse_boards.join(', ')
      leverText.value = val.lever_companies.join(', ')
      ashbyText.value = val.ashby_boards.join(', ')
    }
  },
  { immediate: true }
)

const savingCriteria = ref(false)
const criteriaSavedMsg = ref('')
const savingSettings = ref(false)
const settingsSavedMsg = ref('')

function splitCsv(text: string): string[] {
  return text
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean)
}

async function onSaveCriteria() {
  if (!localCriteria.value) return
  savingCriteria.value = true
  criteriaSavedMsg.value = ''
  try {
    localCriteria.value.keywords = splitCsv(keywordsText.value)
    await saveUserCriteria(localCriteria.value)
    criteriaSavedMsg.value = 'Critères sauvegardés !'
  } finally {
    savingCriteria.value = false
  }
}

async function onSaveSettings() {
  if (!localSettings.value) return
  savingSettings.value = true
  settingsSavedMsg.value = ''
  try {
    localSettings.value.greenhouse_boards = splitCsv(greenhouseText.value)
    localSettings.value.lever_companies = splitCsv(leverText.value)
    localSettings.value.ashby_boards = splitCsv(ashbyText.value)
    await saveUserSettings(localSettings.value)
    settingsSavedMsg.value = 'Configuration enregistrée !'
  } finally {
    savingSettings.value = false
  }
}
</script>
