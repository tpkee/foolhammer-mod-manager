interface ToastMessage {
  id: number
  text: string
}

/** Short confirmation messages, shown top-center by `<app-toast>`. */
export const useToastStore = defineStore('toastStore', () => {
  const messages = ref<ToastMessage[]>([])
  let nextId = 0

  function toast(text: string) {
    // One message at a time, like the design
    messages.value = [
      { id: nextId++, text },
    ]
  }

  function dismiss(id: number) {
    messages.value = messages.value.filter(m => m.id !== id)
  }

  return { messages, toast, dismiss }
})
