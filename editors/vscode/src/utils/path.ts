// Normalize Windows backslashes to forward slashes
export function normalize (filepath: string): string {
  return filepath.replace(/\\/g, '/');
}
