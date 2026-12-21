<template>
  <div>
    <!-- Full offer view (reuses SwipeDeck with Pass/Like disabled + comments placed right below offer, before AI) -->
    <div v-if="selectedJob">
      <SwipeDeck
        :job-override="selectedJob"
        :readonly-mode="true"
        @back="selectedJobId = null"
      >
        <template #after-card>
          <div class="box jf-comments-panel mt-4 mb-2">
            <div class="is-flex is-justify-content-space-between is-align-items-center mb-3">
              <h3 class="title is-6 mb-0">
                <b-icon icon="comment-text-multiple-outline" size="is-small" class="mr-1" />
                {{ t('tracker.comments_title', { count: (selectedJob.comments || []).length }) }}
              </h3>
            </div>

            <div class="mb-3">
              <b-input
                v-model="inlineDraft"
                type="textarea"
                rows="2"
                :placeholder="t('tracker.comments_placeholder')"
                @keydown="onInlineKeydown($event, selectedJob.id)"
              />
              <div class="is-flex is-justify-content-flex-end mt-2">
                <b-button
                  type="is-primary"
                  size="is-small"
                  icon-left="send"
                  :disabled="!inlineDraft.trim()"
                  :loading="savingComment"
                  @click="submitComment(selectedJob.id, 'inline')"
                >
                  {{ t('tracker.comments_add') }}
                </b-button>
              </div>
            </div>

            <div v-if="(selectedJob.comments || []).length === 0" class="has-text-grey is-size-7">
              {{ t('tracker.comments_empty') }}
            </div>

            <div v-else class="jf-comment-list">
              <div
                v-for="comment in sortedComments(selectedJob)"
                :key="comment.id"
                class="jf-comment-item"
              >
                <div class="is-flex is-justify-content-space-between is-align-items-center mb-1">
                  <span class="is-size-7 has-text-grey">{{ formatChoiceDate(comment.created_at) }}</span>
                  <b-button
                    type="is-danger"
                    outlined
                    icon-left="delete-outline"
                    class="jf-comment-delete-btn"
                    :title="t('tracker.comments_delete')"
                    @click="deleteJobComment(selectedJob.id, comment.id)"
                  />
                </div>
                <div class="jf-comment-content">{{ comment.content }}</div>
              </div>
            </div>
          </div>
        </template>
      </SwipeDeck>
    </div>

    <b-tabs v-else v-model="subTab" type="is-boxed" class="mb-4">
      <b-tab-item :label="t('tracker.tab_kanban', { count: savedCount })" icon="view-column">
        <div
          class="columns is-variable is-3 jf-kanban-board"
          :class="{ 'is-dragging-active': Boolean(draggingJobId) }"
        >
          <div
            v-for="col in columns"
            :key="col.status"
            class="column is-3-desktop is-12-mobile"
          >
            <div
              :ref="(el) => setColRef(col.status, el)"
              class="jf-kanban-col"
              :class="{
                'is-drag-over': dragOverCol === col.status,
                'is-drop-candidate': Boolean(draggingJobId) && draggingFromStatus !== col.status,
              }"
            >
              <div class="is-flex is-justify-content-space-between is-align-items-center mb-3">
                <span class="has-text-weight-bold is-size-6">
                  <b-icon :icon="col.icon" size="is-small" :type="col.type" class="mr-1" />
                  {{ t(col.labelKey) }}
                </span>
                <span class="tag is-rounded is-white has-text-weight-bold">
                  {{ jobsByStatus(col.status).length }}
                </span>
              </div>

              <div
                v-if="draggingJobId && draggingFromStatus !== col.status"
                class="jf-drop-banner mb-3"
                :class="{ 'is-active': dragOverCol === col.status }"
              >
                {{ t('tracker.drop_here') }}
              </div>

              <div v-if="jobsByStatus(col.status).length === 0" class="has-text-grey is-size-7 has-text-centered py-5">
                {{ t('tracker.empty_col') }}
              </div>

              <div
                v-for="job in jobsByStatus(col.status)"
                :key="job.id"
                class="jf-kanban-card"
                :class="{ 'is-dragging': draggingJobId === job.id }"
                @pointerdown="onCardPointerDown($event, job)"
              >
                <div class="is-flex is-justify-content-space-between is-align-items-start mb-1 jf-card-header-bg">
                  <div class="is-flex is-align-items-center" style="gap: 0.3rem; min-width: 0;">
                    <span
                      class="jf-drag-handle"
                      :title="t('tracker.drag_hint')"
                      aria-label="Déplacer la carte"
                    >
                      <b-icon icon="drag" size="is-small" />
                    </span>
                    <strong class="is-size-6 jf-selectable">{{ job.company_name }}</strong>
                  </div>
                  <span class="tag is-small is-rounded" :class="job.match_score >= 75 ? 'is-success is-light' : 'is-light'">
                    {{ job.match_score }}%
                  </span>
                </div>

                <div
                  class="is-size-7 has-text-weight-semibold mb-2 jf-selectable"
                  style="cursor: pointer; text-decoration: underline;"
                  @click="!suppressNextClick && (selectedJobId = job.id)"
                >
                  {{ job.title }}
                </div>

                <div class="is-size-7 has-text-grey mb-2 jf-selectable">
                  <div>{{ formatRemoteLabel(job.remote_policy, job.city) }}</div>
                  <div v-if="job.salary_display" class="has-text-success-dark has-text-weight-semibold">
                    {{ job.salary_display }}
                  </div>
                  <div v-if="job.decision_at" class="mt-1">
                    {{ t('tracker.decision_at') }} {{ formatChoiceDate(job.decision_at) }}
                  </div>
                </div>

                <!-- Latest comment preview directly on the card for quick reading -->
                <div
                  v-if="latestComment(job)"
                  class="jf-comment-preview mb-2"
                  :title="t('tracker.comments_preview_tooltip')"
                  @click="!suppressNextClick && openCommentsModal(job.id)"
                >
                  <div class="jf-comment-preview-meta">
                    💬 {{ (job.comments || []).length }} · {{ formatChoiceDate(latestComment(job)!.created_at) }}
                  </div>
                  <div class="jf-comment-preview-text jf-selectable">{{ latestComment(job)!.content }}</div>
                </div>

                <div class="is-flex is-justify-content-space-between is-align-items-center mt-2 jf-card-footer-bg" style="gap: 0.4rem;">
                  <div class="buttons are-small mb-0">
                    <b-button
                      size="is-small"
                      type="is-light"
                      icon-left="eye-outline"
                      @click="!suppressNextClick && (selectedJobId = job.id)"
                    >
                      {{ t('tracker.btn_view') }}
                    </b-button>
                    <b-button
                      size="is-small"
                      :type="(job.comments || []).length > 0 ? 'is-warning' : 'is-light'"
                      :outlined="(job.comments || []).length > 0"
                      icon-left="comment-text-outline"
                      :title="t('tracker.comments_tooltip')"
                      @click="!suppressNextClick && openCommentsModal(job.id)"
                    >
                      {{ (job.comments || []).length || '' }}
                    </b-button>
                    <b-button
                      size="is-small"
                      type="is-primary"
                      outlined
                      icon-left="open-in-new"
                      @click="openOfferAndApply(job)"
                    >
                      {{ t('tracker.btn_offer') }}
                    </b-button>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </b-tab-item>

      <b-tab-item :label="t('tracker.tab_passed', { count: passedJobs.length })" icon="history">
        <div class="box">
          <div v-if="passedJobs.length === 0" class="has-text-centered has-text-grey py-5">
            {{ t('tracker.empty_passed') }}
          </div>

          <b-table v-else :data="passedJobs" hoverable mobile-cards>
            <b-table-column field="company_name" :label="t('tracker.table_company')" v-slot="props">
              <strong>{{ props.row.company_name }}</strong>
            </b-table-column>

            <b-table-column field="title" :label="t('tracker.table_title')" v-slot="props">
              {{ props.row.title }}
            </b-table-column>

            <b-table-column field="remote_policy" :label="t('tracker.table_remote')" v-slot="props">
              {{ formatRemoteLabel(props.row.remote_policy, props.row.city) }}
            </b-table-column>

            <b-table-column field="salary_display" :label="t('tracker.table_salary')" v-slot="props">
              {{ props.row.salary_display || '—' }}
            </b-table-column>

            <b-table-column field="decision_at" :label="t('tracker.table_date')" v-slot="props">
              {{ props.row.decision_at ? formatChoiceDate(props.row.decision_at) : '—' }}
            </b-table-column>

            <b-table-column :label="t('tracker.table_notes')" v-slot="props">
              <b-button
                size="is-small"
                :type="(props.row.comments || []).length > 0 ? 'is-warning' : 'is-light'"
                :outlined="(props.row.comments || []).length > 0"
                icon-left="comment-text-outline"
                :title="latestComment(props.row)?.content || t('tracker.comments_add_tooltip')"
                @click="openCommentsModal(props.row.id)"
              >
                {{ (props.row.comments || []).length }}
              </b-button>
            </b-table-column>

            <b-table-column :label="t('tracker.table_actions')" v-slot="props">
              <div class="buttons are-small">
                <b-button type="is-light" icon-left="eye-outline" @click="selectedJobId = props.row.id">
                  {{ t('tracker.btn_view') }}
                </b-button>
                <b-button type="is-success" outlined icon-left="heart" @click="updateJobStatus(props.row.id, 'liked')">
                  {{ t('tracker.btn_restore') }}
                </b-button>
                <b-button type="is-light" icon-left="undo" @click="updateJobStatus(props.row.id, 'new')">
                  {{ t('tracker.btn_reswipe') }}
                </b-button>
              </div>
            </b-table-column>
          </b-table>
        </div>
      </b-tab-item>
    </b-tabs>

    <!-- Floating ghost card while pointer-dragging -->
    <div
      v-if="draggingJob"
      class="jf-drag-ghost"
      :style="{ left: `${ghostPos.x}px`, top: `${ghostPos.y}px` }"
    >
      <div class="has-text-weight-bold is-size-6">{{ draggingJob.company_name }}</div>
      <div class="is-size-7 has-text-grey">{{ draggingJob.title }}</div>
    </div>

    <!-- Comments modal for comfortable reading & writing -->
    <b-modal v-model="commentsModalOpen" :width="600" scroll="keep" trap-focus>
      <div v-if="modalJob" class="box p-5">
        <div class="is-flex is-justify-content-space-between is-align-items-start mb-4">
          <div>
            <h3 class="title is-5 mb-1">{{ t('tracker.comments_modal_title', { company: modalJob.company_name }) }}</h3>
            <p class="subtitle is-7 has-text-grey mb-0">{{ modalJob.title }}</p>
          </div>
          <button type="button" class="delete" :aria-label="t('tracker.close')" @click="commentsModalOpen = false" />
        </div>

        <div class="mb-4">
          <b-input
            v-model="modalDraft"
            type="textarea"
            rows="3"
            class="jf-comment-modal-textarea"
            :placeholder="t('tracker.comments_placeholder')"
            @keydown="onModalKeydown($event, modalJob.id)"
          />
          <div class="is-flex is-justify-content-flex-end mt-2">
            <b-button
              type="is-primary"
              size="is-small"
              icon-left="send"
              :disabled="!modalDraft.trim()"
              :loading="savingComment"
              @click="submitComment(modalJob.id, 'modal')"
            >
              {{ t('tracker.comments_save') }}
            </b-button>
          </div>
        </div>

        <div v-if="(modalJob.comments || []).length === 0" class="has-text-grey has-text-centered py-4 is-size-7">
          {{ t('tracker.comments_empty') }}
        </div>

        <div v-else class="jf-comment-list jf-comment-list-modal">
          <div
            v-for="comment in sortedComments(modalJob)"
            :key="comment.id"
            class="jf-comment-item"
          >
            <div class="is-flex is-justify-content-space-between is-align-items-center mb-1">
              <span class="is-size-7 has-text-grey has-text-weight-semibold">
                {{ formatChoiceDate(comment.created_at) }}
              </span>
              <b-button
                type="is-danger"
                outlined
                icon-left="delete-outline"
                class="jf-comment-delete-btn"
                :title="t('tracker.comments_delete')"
                @click="deleteJobComment(modalJob.id, comment.id)"
              />
            </div>
            <div class="jf-comment-content">{{ comment.content }}</div>
          </div>
        </div>
      </div>
    </b-modal>
  </div>
</template>

<script setup lang="ts">
import {
  formatRemoteLabel,
  type JobComment,
  type JobOffer,
  type JobStatus,
} from '~/composables/useJobFinder'

const { jobs, updateJobStatus, addJobComment, deleteJobComment, openOfferAndApply } = useJobFinder()
const { t, intlLocale } = useI18n()
const subTab = ref(0)
const selectedJobId = ref<string | null>(null)
const selectedJob = computed(() =>
  selectedJobId.value ? jobs.value.find((j) => j.id === selectedJobId.value) ?? null : null
)

const commentsModalOpen = ref(false)
const modalJobId = ref<string | null>(null)
const modalJob = computed(() =>
  modalJobId.value ? jobs.value.find((j) => j.id === modalJobId.value) ?? null : null
)
const modalDraft = ref('')
const inlineDraft = ref('')
const savingComment = ref(false)

// Pointer-based Drag & Drop (100% reliable in macOS WKWebView, Windows, Linux, mobile)
const draggingJobId = ref<string | null>(null)
const draggingFromStatus = ref<JobStatus | null>(null)
const dragOverCol = ref<JobStatus | null>(null)
const ghostPos = reactive({ x: 0, y: 0 })
const colElements: Partial<Record<JobStatus, HTMLElement>> = {}

const draggingJob = computed(() =>
  draggingJobId.value ? jobs.value.find((j) => j.id === draggingJobId.value) ?? null : null
)

let pendingDrag: { job: JobOffer; startX: number; startY: number } | null = null
let suppressNextClick = false

function setColRef(status: JobStatus, el: unknown) {
  if (el instanceof HTMLElement) {
    colElements[status] = el
  } else {
    delete colElements[status]
  }
}

function findColumnAtPoint(x: number, y: number): JobStatus | null {
  for (const col of columns) {
    const el = colElements[col.status]
    if (!el) continue
    const rect = el.getBoundingClientRect()
    if (x >= rect.left && x <= rect.right && y >= rect.top && y <= rect.bottom) {
      return col.status
    }
  }
  return null
}

function onCardPointerDown(event: PointerEvent, job: JobOffer) {
  if (event.button !== 0) return
  const target = event.target as HTMLElement | null
  if (target?.closest('button, a, input, textarea, select')) return

  pendingDrag = { job, startX: event.clientX, startY: event.clientY }
  window.addEventListener('pointermove', onWindowPointerMove)
  window.addEventListener('pointerup', onWindowPointerUp)
  window.addEventListener('pointercancel', onWindowPointerUp)
}

function onWindowPointerMove(event: PointerEvent) {
  if (!pendingDrag) return
  const dx = event.clientX - pendingDrag.startX
  const dy = event.clientY - pendingDrag.startY

  if (!draggingJobId.value) {
    if (Math.hypot(dx, dy) < 6) return
    draggingJobId.value = pendingDrag.job.id
    draggingFromStatus.value = pendingDrag.job.status
    window.getSelection()?.removeAllRanges()
  }

  ghostPos.x = event.clientX
  ghostPos.y = event.clientY

  const hovered = findColumnAtPoint(event.clientX, event.clientY)
  dragOverCol.value = hovered && hovered !== draggingFromStatus.value ? hovered : null
}

async function onWindowPointerUp() {
  window.removeEventListener('pointermove', onWindowPointerMove)
  window.removeEventListener('pointerup', onWindowPointerUp)
  window.removeEventListener('pointercancel', onWindowPointerUp)

  const jobId = draggingJobId.value
  const targetStatus = dragOverCol.value
  const didDrag = Boolean(jobId)

  pendingDrag = null
  draggingJobId.value = null
  draggingFromStatus.value = null
  dragOverCol.value = null

  if (didDrag) {
    suppressNextClick = true
    setTimeout(() => {
      suppressNextClick = false
    }, 80)
  }

  if (jobId && targetStatus) {
    const job = jobs.value.find((j) => j.id === jobId)
    if (job && job.status !== targetStatus) {
      await updateJobStatus(jobId, targetStatus)
    }
  }
}

onBeforeUnmount(() => {
  window.removeEventListener('pointermove', onWindowPointerMove)
  window.removeEventListener('pointerup', onWindowPointerUp)
  window.removeEventListener('pointercancel', onWindowPointerUp)
})

const columns: { status: JobStatus; labelKey: string; icon: string; type: string }[] = [
  { status: 'liked', labelKey: 'tracker.col_liked', icon: 'heart', type: 'is-danger' },
  { status: 'applied', labelKey: 'tracker.col_applied', icon: 'send', type: 'is-info' },
  { status: 'in_process', labelKey: 'tracker.col_in_process', icon: 'account-clock', type: 'is-warning' },
  { status: 'rejected', labelKey: 'tracker.col_rejected', icon: 'close-circle', type: 'is-dark' },
]

function jobsByStatus(status: JobStatus) {
  return jobs.value.filter((j) => j.status === status)
}

function sortedComments(job: JobOffer): JobComment[] {
  return [...(job.comments || [])].sort(
    (a, b) => new Date(b.created_at).getTime() - new Date(a.created_at).getTime()
  )
}

function latestComment(job: JobOffer): JobComment | null {
  const list = sortedComments(job)
  return list.length > 0 ? list[0] : null
}

function openCommentsModal(jobId: string) {
  modalJobId.value = jobId
  modalDraft.value = ''
  commentsModalOpen.value = true
}

async function submitComment(jobId: string, source: 'modal' | 'inline') {
  const draft = source === 'modal' ? modalDraft : inlineDraft
  if (!draft.value.trim() || savingComment.value) return
  savingComment.value = true
  try {
    const ok = await addJobComment(jobId, draft.value)
    if (ok) {
      draft.value = ''
    }
  } finally {
    savingComment.value = false
  }
}

function onModalKeydown(e: KeyboardEvent, jobId: string) {
  if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
    e.preventDefault()
    submitComment(jobId, 'modal')
  }
}

function onInlineKeydown(e: KeyboardEvent, jobId: string) {
  if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
    e.preventDefault()
    submitComment(jobId, 'inline')
  }
}

const passedJobs = computed(() => jobs.value.filter((j) => j.status === 'passed'))
const savedCount = computed(
  () =>
    jobs.value.filter((j) => ['liked', 'applied', 'in_process', 'rejected'].includes(j.status))
      .length
)

function formatChoiceDate(iso: string) {
  try {
    return new Date(iso).toLocaleString(intlLocale.value, {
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
