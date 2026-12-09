<template>
  <tbody>
    <tr v-for="i in rows" :key="i">
      <td
        v-for="column in columns"
        :key="column.id"
        class="p-2.5"
      >
        <div class="h-4 bg-gray-700 rounded animate-pulse" />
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
