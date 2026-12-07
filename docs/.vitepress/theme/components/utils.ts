import { computed, onMounted, ref, type Ref } from 'vue'

export function useRouteQuery<T extends string | boolean>(
  name: string,
  defaultValue?: T,
  reload = false,
) {
  const value = ref<string | boolean | undefined>(defaultValue)

  // The flags live in the URL and in localStorage, neither of which exists while
  // VitePress prerenders. Read them after mount instead of during setup: the
  // server and the first client render then agree, and hydration picks the real
  // value up right after.
  onMounted(() => {
    value.value =
      new URLSearchParams(location.search).get(name) || localStorage.getItem(name) || defaultValue
  })

  return computed({
    get() {
      return value.value === 'true' ? true : value.value === 'false' ? false : value.value
    },
    set(v) {
      const searchParams = new URLSearchParams(location.search)
      if (v === defaultValue) {
        searchParams.delete(name)
      } else {
        searchParams.set(name.toString(), v as string)
      }
      const url = `${location.pathname}${searchParams.size ? '?' : ''}${searchParams.toString()}`
      if (reload) location.replace(url)
      else history.replaceState({}, '', url + location.hash)
      localStorage.setItem(name, v)
      value.value = v
    },
  }) as unknown as Ref<T>
}
