<template>
  <img
    v-if="currentSrc"
    :src="currentSrc"
    :alt="companyName"
    class="jf-company-logo"
    @error="onImageError"
  />
  <div v-else class="jf-company-avatar">
    {{ companyName.slice(0, 2).toUpperCase() }}
  </div>
</template>

<script setup lang="ts">
const props = defineProps<{
  companyName: string
  primaryLogo?: string | null
}>()

const candidates = computed(() => {
  const slug = props.companyName
    .toLowerCase()
    .replace(/[^a-z0-9]/g, '')
  const list: string[] = []
  if (props.primaryLogo) list.push(props.primaryLogo)
  if (slug) {
    list.push(`https://logo.clearbit.com/${slug}.com`)
    list.push(`https://icons.duckduckgo.com/ip3/${slug}.com.ico`)
    list.push(`https://www.google.com/s2/favicons?domain=${slug}.com&sz=128`)
  }
  return [...new Set(list)]
})

const idx = ref(0)
watch(
  () => [props.companyName, props.primaryLogo],
  () => {
    idx.value = 0
  }
)

const currentSrc = computed(() => candidates.value[idx.value] || null)

function onImageError() {
  idx.value += 1
}
</script>
