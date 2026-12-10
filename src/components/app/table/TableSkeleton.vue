<template>
  <tbody>
    <tr v-for="i in rows" :key="i">
      <td
        v-for="column in columns"
        :key="column.id"
        class="py-2.5 px-[5px] first:pl-3.5 last:pr-3.5"
      >
        <div class="h-4 bg-line-2 rounded animate-pulse" />
      </td>
    </tr>
  </tbody>
</template>

<script setup lang="ts">
withDefaults(defineProps<{
  columns: Array<{ id: string }>
  rows?: number
}>(), { rows: 5 })
</script>
