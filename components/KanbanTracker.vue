<template>
  <div>
    <!-- Full offer view (reuses SwipeDeck with Pass/Like disabled) -->
    <SwipeDeck
      v-if="selectedJob"
      :job-override="selectedJob"
      :readonly-mode="true"
      @back="selectedJobId = null"
    />

    <b-tabs v-else v-model="subTab" type="is-boxed" class="mb-4">
      <b-tab-item :label="`Suivi Kanban (${savedCount})`" icon="view-column">
        <div class="columns is-variable is-3">
          <div
            v-for="col in columns"
            :key="col.status"
            class="column is-3-desktop is-12-mobile"
          >
            <div class="jf-kanban-col">
              <div class="is-flex is-justify-content-space-between is-align-items-center mb-3">
                <span class="has-text-weight-bold is-size-6">
                  <b-icon :icon="col.icon" size="is-small" :type="col.type" class="mr-1" />
                  {{ col.label }}
                </span>
                <span class="tag is-rounded is-white has-text-weight-bold">
                  {{ jobsByStatus(col.status).length }}
                </span>
              </div>

              <div v-if="jobsByStatus(col.status).length === 0" class="has-text-grey is-size-7 has-text-centered py-5">
                Aucune offre dans cette colonne
              </div>

              <div
                v-for="job in jobsByStatus(col.status)"
                :key="job.id"
                class="jf-kanban-card"
              >
                <div class="is-flex is-justify-content-space-between is-align-items-start mb-1">
                  <strong class="is-size-6">{{ job.company_name }}</strong>
                  <span class="tag is-small is-rounded" :class="job.match_score >= 75 ? 'is-success is-light' : 'is-light'">
                    {{ job.match_score }}%
                  </span>
                </div>

                <div
                  class="is-size-7 has-text-weight-semibold mb-2"
                  style="cursor: pointer; text-decoration: underline;"
                  @click="selectedJobId = job.id"
                >
                  {{ job.title }}
                </div>

                <div class="is-size-7 has-text-grey mb-2">
                  <div>{{ formatRemoteLabel(job.remote_policy, job.city) }}</div>
                  <div v-if="job.salary_display" class="has-text-success-dark has-text-weight-semibold">
                    {{ job.salary_display }}
                  </div>
                  <div v-if="job.decision_at" class="mt-1">
                    Choix le : {{ formatChoiceDate(job.decision_at) }}
                  </div>
                </div>

                <div class="is-flex is-justify-content-space-between is-align-items-center mt-2" style="gap: 0.4rem;">
                  <div class="buttons are-small mb-0">
                    <b-button
                      size="is-small"
                      type="is-light"
                      icon-left="eye-outline"
                      @click="selectedJobId = job.id"
                    >
                      Fiche
                    </b-button>
                    <b-button
                      size="is-small"
                      type="is-primary"
                      outlined
                      icon-left="open-in-new"
                      @click="openOfferAndApply(job)"
                    >
                      Offre
                    </b-button>
                  </div>

                  <b-select
                    size="is-small"
                    :model-value="job.status"
                    @update:model-value="(val: JobStatus) => updateJobStatus(job.id, val)"
                  >
                    <option value="liked">Liked</option>
                    <option value="applied">Postulé</option>
                    <option value="in_process">En process</option>
                    <option value="rejected">Refusé</option>
                    <option value="passed">Non retenue</option>
                  </b-select>
                </div>
              </div>
            </div>
          </div>
        </div>
      </b-tab-item>

      <b-tab-item :label="`Offres non retenues (${passedJobs.length})`" icon="history">
        <div class="box">
          <div v-if="passedJobs.length === 0" class="has-text-centered has-text-grey py-5">
            Aucune offre passée pour le moment.
          </div>

          <b-table v-else :data="passedJobs" hoverable mobile-cards>
            <b-table-column field="company_name" label="Entreprise" v-slot="props">
              <strong>{{ props.row.company_name }}</strong>
            </b-table-column>

            <b-table-column field="title" label="Poste" v-slot="props">
              {{ props.row.title }}
            </b-table-column>

            <b-table-column field="remote_policy" label="Remote / Lieu" v-slot="props">
              {{ formatRemoteLabel(props.row.remote_policy, props.row.city) }}
            </b-table-column>

            <b-table-column field="salary_display" label="Salaire / TJM" v-slot="props">
              {{ props.row.salary_display || '—' }}
            </b-table-column>

            <b-table-column field="decision_at" label="Date du choix" v-slot="props">
              {{ props.row.decision_at ? formatChoiceDate(props.row.decision_at) : '—' }}
            </b-table-column>

            <b-table-column label="Actions" v-slot="props">
              <div class="buttons are-small">
                <b-button type="is-light" icon-left="eye-outline" @click="selectedJobId = props.row.id">
                  Fiche
                </b-button>
                <b-button type="is-success" outlined icon-left="heart" @click="updateJobStatus(props.row.id, 'liked')">
                  Repêcher (Liked)
                </b-button>
                <b-button type="is-light" icon-left="undo" @click="updateJobStatus(props.row.id, 'new')">
                  Re-swiper
                </b-button>
              </div>
            </b-table-column>
          </b-table>
        </div>
      </b-tab-item>
    </b-tabs>
  </div>
</template>

<script setup lang="ts">
import {
  formatRemoteLabel,
  type JobStatus,
} from '~/composables/useJobFinder'

const { jobs, updateJobStatus, openOfferAndApply } = useJobFinder()
const subTab = ref(0)
const selectedJobId = ref<string | null>(null)
const selectedJob = computed(() =>
  selectedJobId.value ? jobs.value.find((j) => j.id === selectedJobId.value) ?? null : null
)

const columns: { status: JobStatus; label: string; icon: string; type: string }[] = [
  { status: 'liked', label: 'Liked', icon: 'heart', type: 'is-danger' },
  { status: 'applied', label: 'Postulé', icon: 'send', type: 'is-info' },
  { status: 'in_process', label: 'En process', icon: 'account-clock', type: 'is-warning' },
  { status: 'rejected', label: 'Refusé', icon: 'close-circle', type: 'is-dark' },
]

function jobsByStatus(status: JobStatus) {
  return jobs.value.filter((j) => j.status === status)
}

const passedJobs = computed(() => jobs.value.filter((j) => j.status === 'passed'))
const savedCount = computed(
  () =>
    jobs.value.filter((j) => ['liked', 'applied', 'in_process', 'rejected'].includes(j.status))
      .length
)

function formatChoiceDate(iso: string) {
  try {
    return new Date(iso).toLocaleString('fr-FR', {
      day: '2-digit',
      month: '2-digit',
      year: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
    })
  } catch {
    return iso
  }
}
</script>
