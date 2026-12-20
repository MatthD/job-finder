import { invoke } from '@tauri-apps/api/core'
import { openUrl } from '@tauri-apps/plugin-opener'

export type ContractType = 'cdi' | 'freelance' | 'both'
export type RemotePolicy = 'full_remote' | 'hybrid' | 'onsite' | 'unknown'
export type JobStatus = 'new' | 'liked' | 'applied' | 'in_process' | 'rejected' | 'passed'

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
  url: string
  sources: string[]
  source_urls: string[]
  published_at?: string | null
  match_score: number
  match_reasons: string[]
  status: JobStatus
  decision_at?: string | null
}

export interface UserCriteria {
  job_title: string
  keywords: string[]
  remote_preference: RemotePolicy
  any_remote: boolean
  contract_type: ContractType
  salary_min?: number | null
  salary_max?: number | null
  tjm_min?: number | null
  tjm_max?: number | null
  city: string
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
  use_demo_fallback: boolean
}

export interface SearchFilter {
  query: string
  contract_type: ContractType | null
  remote_policy: RemotePolicy | null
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
      return '100% Full Remote'
    case 'hybrid':
      return city ? `Hybride · ${city}` : 'Hybride'
    case 'onsite':
      return city ? `Sur site · ${city}` : 'Sur site'
    default:
      return city ? `Lieu · ${city}` : 'Politique non précisée'
  }
}

export function formatContractLabel(c: ContractType): string {
  switch (c) {
    case 'cdi':
      return 'CDI'
    case 'freelance':
      return 'Freelance'
    case 'both':
      return 'CDI / Freelance'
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

export function useJobFinder() {
  const jobs = useState<JobOffer[]>('jf-jobs', () => [])
  const criteria = useState<UserCriteria | null>('jf-criteria', () => null)
  const settings = useState<ApiSettings | null>('jf-settings', () => null)
  const summary = useState<SearchSummary | null>('jf-summary', () => null)
  const loading = useState<boolean>('jf-loading', () => false)
  const errorMsg = useState<string | null>('jf-error', () => null)

  const filter = useState<SearchFilter>('jf-filter', () => ({
    query: '',
    contract_type: null,
    remote_policy: null,
    only_with_salary: false,
    min_match_score: 0,
  }))

  async function initData() {
    loading.value = true
    errorMsg.value = null
    try {
      const [c, s, j] = await Promise.all([
        invoke<UserCriteria>('get_criteria'),
        invoke<ApiSettings>('get_settings'),
        invoke<JobOffer[]>('get_jobs', { filter: null }),
      ])
      criteria.value = c
      settings.value = s
      jobs.value = j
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

  async function refreshFilteredJobs() {
    try {
      jobs.value = await invoke<JobOffer[]>('get_jobs', { filter: filter.value })
    } catch (e: any) {
      errorMsg.value = String(e)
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

  async function saveUserCriteria(newCriteria: UserCriteria) {
    await invoke('save_criteria', { criteria: newCriteria })
    criteria.value = newCriteria
    jobs.value = await invoke<JobOffer[]>('rescore_saved_jobs')
  }

  async function saveUserSettings(newSettings: ApiSettings) {
    await invoke('save_settings', { settings: newSettings })
    settings.value = newSettings
  }

  return {
    jobs,
    criteria,
    settings,
    summary,
    loading,
    errorMsg,
    filter,
    initData,
    runSearch,
    refreshFilteredJobs,
    updateJobStatus,
    openOfferAndApply,
    saveUserCriteria,
    saveUserSettings,
  }
}
