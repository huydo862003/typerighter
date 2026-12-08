// Tailwind v4 default breakpoints, mirrored for use in JS/TS
// Keep in sync with tailwindcss defaults (sm/md/lg/xl/2xl)

import {
  useMediaQuery,
} from './useMediaQuery';

export const BREAKPOINT_SM = 640;
export const BREAKPOINT_MD = 768;
export const BREAKPOINT_LG = 1024;
export const BREAKPOINT_XL = 1280;
export const BREAKPOINT_2XL = 1536;

// Side panel requires enough room for content + panel side by side
export const BREAKPOINT_SIDE_PANEL = BREAKPOINT_MD;

export function useBreakpoint (minWidth: number) {
  return useMediaQuery(`(min-width: ${minWidth}px)`);
}

export function useCanSidePanel () {
  return useBreakpoint(BREAKPOINT_SIDE_PANEL);
}

export function useIs2xl () {
  return useBreakpoint(BREAKPOINT_2XL);
}

export function useIsLg () {
  return useBreakpoint(BREAKPOINT_LG);
}

export function useIsMd () {
  return useBreakpoint(BREAKPOINT_MD);
}

export function useIsSm () {
  return useBreakpoint(BREAKPOINT_SM);
}

export function useIsXl () {
  return useBreakpoint(BREAKPOINT_XL);
}
