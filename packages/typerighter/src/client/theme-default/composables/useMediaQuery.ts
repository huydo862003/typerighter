import {
  ref, onMounted, onUnmounted,
} from 'vue';

// returns false on SSR - reads real value synchronously on client to avoid flash
export function useMediaQuery (query: string) {
  const matches = ref(typeof window === 'undefined' ? false : window.matchMedia(query).matches);
  let mediaQuery: MediaQueryList | undefined = undefined;

  function handleChange (event: MediaQueryListEvent): void {
    matches.value = event.matches;
  }

  onMounted(() => {
    mediaQuery = window.matchMedia(query);
    matches.value = mediaQuery.matches;
    mediaQuery?.addEventListener('change', handleChange);
  });

  onUnmounted(() => {
    mediaQuery?.removeEventListener('change', handleChange);
  });

  return matches;
}
