import { invoke } from '@tauri-apps/api/core'
import { openUrl } from '@tauri-apps/plugin-opener'

export type ContractType = 'cdi' | 'freelance' | 'both'
export type RemotePolicy = 'full_remote' | 'hybrid' | 'onsite' | 'unknown'
export type GeoScope =
  | 'france'
  | 'germany'
  | 'luxembourg'
  | 'united_kingdom'
  | 'switzerland'
  | 'europe'
  | 'us'
  | 'asia'
  | 'world'
export type JobStatus = 'new' | 'liked' | 'applied' | 'in_process' | 'rejected' | 'passed'

export interface MatchedTerm {
  term: string
  kind: 'job_title' | 'keyword' | 'both' | string
}

export interface JobOffer {
  id: string
  title: string
  company_name: string
  company_logo?: string | null
  remote_policy: RemotePolicy
  city?: string | null
  country?: string | null
  contract_type: ContractType
  salary_display?: string | null
  salary_min?: number | null
  salary_max?: number | null
  is_tjm: boolean
  currency: string
  description: string
  description_is_html: boolean
  language: string
  url: string
  sources: string[]
  source_urls: string[]
  published_at?: string | null
  match_score: number
  match_reasons: string[]
  matched_terms: string[]
  matched_term_details?: MatchedTerm[]
  ai_summary: string[]
  ai_pitch: string
  ai_missing_points?: string[]
  ai_cover_letter?: string
  ai_company_info?: string
  ai_geo_scope?: GeoScope | null
  ai_analyzed?: boolean
  status: JobStatus
  decision_at?: string | null
}

export interface UserCriteria {
  job_title: string
  keywords: string[]
  remote_preference: RemotePolicy
  any_remote: boolean
  geo_scope: GeoScope
  preferred_language: string
  contract_type: ContractType
  salary_min?: number | null
  salary_max?: number | null
  tjm_min?: number | null
  tjm_max?: number | null
  city: string
  cv_filename?: string
  cv_text?: string
}

export interface AiProviderConfig {
  api_key: string
  model: string
  base_url?: string
}

export interface ApiSettings {
  france_travail_client_id: string
  france_travail_client_secret: string
  adzuna_app_id: string
  adzuna_app_key: string
  adzuna_country: string
  rapidapi_key: string
  theirstack_api_key: string
  greenhouse_boards: string[]
  lever_companies: string[]
  ashby_boards: string[]
  ai_provider: string
  ai_api_key: string
  ai_model: string
  ai_base_url: string
  ai_configs?: Record<string, AiProviderConfig>
  use_demo_fallback: boolean
}

export interface AtsPresets {
  greenhouse: string[]
  lever: string[]
  ashby: string[]
}

export type ApiSource =
  | 'france_travail'
  | 'adzuna'
  | 'google_jobs'
  | 'their_stack'
  | 'greenhouse'
  | 'lever'
  | 'ashby'
  | 'demo'

export type SortBy = 'match_score' | 'highest_salary'

export interface SearchFilter {
  query: string
  contract_type: ContractType | null
  remote_policy: RemotePolicy | null
  geo_scope: GeoScope | null
  source: ApiSource | null
  sort_by: SortBy
  only_with_salary: boolean
  min_match_score: number
}

export interface SearchSummary {
  total_fetched: number
  total_after_dedup: number
  duplicates_merged: number
  source_counts: [string, number][]
  warnings: string[]
}

export function formatRemoteLabel(policy: RemotePolicy, city?: string | null): string {
  switch (policy) {
    case 'full_remote':
      return '🏠 100% Full Remote'
    case 'hybrid':
      return city ? `🔀 Hybride · ${city}` : '🔀 Hybride'
    case 'onsite':
      return city ? `📍 Sur site · ${city}` : '📍 Sur site'
    default:
      return city ? `📍 Lieu · ${city}` : 'Politique non précisée'
  }
}

export function formatContractLabel(c: ContractType): string {
  switch (c) {
    case 'cdi':
      return '🏢 CDI'
    case 'freelance':
      return '🚀 Freelance'
    case 'both':
      return '💼 CDI / Freelance'
  }
}

export function formatSourceLabel(src: string): string {
  const map: Record<string, string> = {
    france_travail: 'France Travail',
    adzuna: 'Adzuna',
    google_jobs: 'Google Jobs',
    their_stack: 'TheirStack',
    greenhouse: 'Greenhouse',
    lever: 'Lever',
    ashby: 'Ashby',
    demo: 'Démo',
  }
  return map[src] || src
}

export function formatLanguageBadge(lang: string): string {
  const map: Record<string, string> = {
    fr: '🇫🇷 FR',
    en: '🇬🇧 EN',
    es: '🇪🇸 ES',
    de: '🇩🇪 DE',
  }
  return map[lang?.toLowerCase()] || `🌐 ${(lang || 'FR').toUpperCase()}`
}

export function formatGeoScopeBadge(geo?: GeoScope | null): string {
  const map: Record<string, string> = {
    france: '🇫🇷 France',
    germany: '🇩🇪 Allemagne',
    luxembourg: '🇱🇺 Luxembourg',
    united_kingdom: '🇬🇧 Grande-Bretagne',
    switzerland: '🇨🇭 Suisse',
    europe: '🇪🇺 Europe',
    us: '🇺🇸 US',
    asia: '🌏 Asie',
    world: '🌎 World',
  }
  return geo ? map[geo] || '' : ''
}

function escapeHtml(str: string): string {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;')
}

function escapeRegExp(str: string): string {
  return str.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
}

function tooltipLabelForTerm(word: string, details: MatchedTerm[]): string {
  const found = details.find((d) => d.term.toLowerCase() === word.toLowerCase())
  if (!found) return 'Matché : Mot-clé / Métier'
  if (found.kind === 'job_title') return 'Matché : Métier / Poste'
  if (found.kind === 'keyword') return 'Matché : Mot-clé / Stack'
  return 'Matché : Métier & Mot-clé'
}

export function renderLightMarkdown(raw: string): string {
  const escaped = escapeHtml(raw || '')
  return escaped
    .replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>')
    .replace(/(^|[^*])\*([^*\n]+)\*/g, '$1<em>$2</em>')
    .replace(/\n/g, '<br>')
}

export function highlightPlainText(
  text: string,
  terms: string[],
  details: MatchedTerm[] = []
): string {
  const safe = escapeHtml(text)
  const cleanTerms = [...new Set(terms.map((t) => t.trim()).filter((t) => t.length >= 2))]
  if (cleanTerms.length === 0) return safe
  const pattern = new RegExp(`(${cleanTerms.map(escapeRegExp).join('|')})`, 'gi')
  return safe.replace(pattern, (m) => {
    const tip = escapeHtml(tooltipLabelForTerm(m, details))
    return `<mark class="jf-highlight" data-tooltip="${tip}" title="${tip}">${m}</mark>`
  })
}

/**
 * Sanitizes HTML and highlights matched_terms only inside text nodes (never inside tag attributes).
 */
export function sanitizeAndHighlightHtml(
  rawHtml: string,
  terms: string[],
  details: MatchedTerm[] = []
): string {
  if (typeof window === 'undefined') return rawHtml
  const doc = new DOMParser().parseFromString(rawHtml, 'text/html')

  // Remove dangerous tags & event attributes
  doc.querySelectorAll('script, style, iframe, object, embed').forEach((el) => el.remove())
  doc.querySelectorAll('*').forEach((el) => {
    for (const attr of [...el.attributes]) {
      if (attr.name.toLowerCase().startsWith('on') || attr.value.toLowerCase().includes('javascript:')) {
        el.removeAttribute(attr.name)
      }
    }
  })

  const cleanTerms = [...new Set(terms.map((t) => t.trim()).filter((t) => t.length >= 2))]
  if (cleanTerms.length > 0) {
    const pattern = new RegExp(`(${cleanTerms.map(escapeRegExp).join('|')})`, 'gi')
    const walker = doc.createTreeWalker(doc.body, NodeFilter.SHOW_TEXT)
    const textNodes: Text[] = []
    let node: Node | null
    while ((node = walker.nextNode())) {
      if (node.nodeValue && pattern.test(node.nodeValue)) {
        textNodes.push(node as Text)
      }
      pattern.lastIndex = 0
    }
    for (const tNode of textNodes) {
      const span = doc.createElement('span')
      span.innerHTML = escapeHtml(tNode.nodeValue || '').replace(pattern, (m) => {
        const tip = escapeHtml(tooltipLabelForTerm(m, details))
        return `<mark class="jf-highlight" data-tooltip="${tip}" title="${tip}">${m}</mark>`
      })
      tNode.parentNode?.replaceChild(span, tNode)
    }
  }

  return doc.body.innerHTML
}

export function useJobFinder() {
  const jobs = useState<JobOffer[]>('jf-jobs', () => [])
  const criteria = useState<UserCriteria | null>('jf-criteria', () => null)
  const settings = useState<ApiSettings | null>('jf-settings', () => null)
  const atsPresets = useState<AtsPresets | null>('jf-ats-presets', () => null)
  const summary = useState<SearchSummary | null>('jf-summary', () => null)
  const loading = useState<boolean>('jf-loading', () => false)
  const aiLoading = useState<boolean>('jf-ai-loading', () => false)
  const companyInfoLoading = useState<boolean>('jf-company-info-loading', () => false)
  const errorMsg = useState<string | null>('jf-error', () => null)

  const filter = useState<SearchFilter>('jf-filter', () => ({
    query: '',
    contract_type: null,
    remote_policy: null,
    geo_scope: null,
    source: null,
    sort_by: 'match_score',
    only_with_salary: false,
    min_match_score: 0,
  }))

  async function initData() {
    loading.value = true
    errorMsg.value = null
    try {
      const [c, s, presets, j] = await Promise.all([
        invoke<UserCriteria>('get_criteria'),
        invoke<ApiSettings>('get_settings'),
        invoke<AtsPresets>('get_ats_presets'),
        invoke<JobOffer[]>('get_jobs', { filter: null }),
      ])
      criteria.value = c
      if (typeof navigator !== 'undefined' && !c.preferred_language) {
        criteria.value.preferred_language = navigator.language.slice(0, 2).toLowerCase() || 'fr'
      }
      settings.value = s
      atsPresets.value = presets
      jobs.value = j
      if (j.some((offer) => !offer.ai_geo_scope) && s.ai_provider !== 'none') {
        invoke<JobOffer[]>('classify_all_geo_scopes')
          .then((updated) => {
            jobs.value = updated
          })
          .catch(() => {})
      }
    } catch (e: any) {
      errorMsg.value = String(e)
    } finally {
      loading.value = false
    }
  }

  async function runSearch() {
    loading.value = true
    errorMsg.value = null
    try {
      const [fetchedJobs, sum] = await invoke<[JobOffer[], SearchSummary]>('search_jobs', {
        filter: filter.value,
      })
      jobs.value = fetchedJobs
      summary.value = sum
    } catch (e: any) {
      errorMsg.value = String(e)
    } finally {
      loading.value = false
    }
  }

  async function reanalyzeAi(jobId?: string | null) {
    const targetId = jobId ?? jobs.value.find((j) => j.status === 'new')?.id ?? null
    if (!targetId || aiLoading.value) return
    aiLoading.value = true
    errorMsg.value = null
    try {
      // Single unified AI request fetches score, geo, summary, company info, pitch, considerations, and cover letter
      jobs.value = await invoke<JobOffer[]>('reanalyze_ai_jobs', {
        jobId: targetId,
        filter: filter.value,
      })
    } catch (e: any) {
      errorMsg.value = String(e)
    } finally {
      aiLoading.value = false
    }
  }

  async function ensureAiForTopJobs() {
    // Full AI analysis runs lazily only for the currently displayed offer in SwipeDeck.
  }

  async function refreshFilteredJobs(_triggerAi = false) {
    loading.value = true
    try {
      jobs.value = await invoke<JobOffer[]>('get_jobs', { filter: filter.value })
    } catch (e: any) {
      errorMsg.value = String(e)
    } finally {
      loading.value = false
    }
  }

  async function updateJobStatus(id: string, status: JobStatus) {
    try {
      const updated = await invoke<JobOffer | null>('update_job_status', { id, status })
      if (updated) {
        const idx = jobs.value.findIndex((j) => j.id === id)
        if (idx !== -1) {
          jobs.value[idx] = updated
        }
      }
    } catch (e: any) {
      errorMsg.value = String(e)
    }
  }

  async function openOfferAndApply(job: JobOffer) {
    if (job.url) {
      try {
        await openUrl(job.url)
      } catch {
        window.open(job.url, '_blank', 'noopener,noreferrer')
      }
    }
    if (job.status === 'new' || job.status === 'liked') {
      await updateJobStatus(job.id, 'applied')
    }
  }

  async function saveUserCriteria(newCriteria: UserCriteria, regenerateTop10 = false) {
    await invoke('save_criteria', { criteria: newCriteria })
    criteria.value = newCriteria
    jobs.value = await invoke<JobOffer[]>('rescore_saved_jobs')
    if (regenerateTop10) {
      await reanalyzeAi(null)
    }
  }

  async function fetchCompanyInfo(jobId: string) {
    if (!jobId || companyInfoLoading.value) return
    companyInfoLoading.value = true
    errorMsg.value = null
    try {
      const updated = await invoke<JobOffer | null>('fetch_company_info', { jobId })
      if (updated) {
        const idx = jobs.value.findIndex((j) => j.id === updated.id)
        if (idx !== -1) {
          jobs.value[idx] = {
            ...jobs.value[idx],
            ai_company_info: updated.ai_company_info,
          }
        }
      }
    } catch (e: any) {
      errorMsg.value = String(e)
    } finally {
      companyInfoLoading.value = false
    }
  }

  async function extractCvText(filename: string, bytes: number[]): Promise<string> {
    return invoke<string>('extract_cv_text', { filename, bytes })
  }

  async function saveUserSettings(newSettings: ApiSettings) {
    await invoke('save_settings', { settings: newSettings })
    settings.value = newSettings
  }

  const hasProfileData = computed(() => {
    return Boolean(criteria.value?.cv_text?.trim())
  })

  return {
    jobs,
    criteria,
    settings,
    atsPresets,
    summary,
    loading,
    aiLoading,
    companyInfoLoading,
    errorMsg,
    filter,
    hasProfileData,
    initData,
    runSearch,
    reanalyzeAi,
    ensureAiForTopJobs,
    fetchCompanyInfo,
    refreshFilteredJobs,
    updateJobStatus,
    openOfferAndApply,
    saveUserCriteria,
    saveUserSettings,
    extractCvText,
  }
}
