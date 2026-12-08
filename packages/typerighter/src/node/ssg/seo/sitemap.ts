
import {
  escapeHtml, formatIsoDate, stripLeadingSlash,
} from '@/shared';

export function buildRobotsText (origin: string, base: string): string {
  return `User-agent: *
Allow: /

Sitemap: ${origin}${base}sitemap.xml
`;
}

// sitemap entries use absolute URLs when origin is set
export function buildSitemap (
  pageRoutes: string[],
  base: string,
  origin?: string,
  mtimeMap?: Map<string, number>,
): string {
  const prefix = origin ?? '';
  const urls = pageRoutes
    .map((route) => {
      const location = escapeHtml(prefix + base + stripLeadingSlash(route));
      const mtime = mtimeMap?.get(route);
      const lastmod = mtime === undefined
        ? ''
        : `<lastmod>${formatIsoDate(mtime * 1000)}</lastmod>`;
      const priority = `<priority>${getPagePriority(route)}</priority>`;

      return `  <url><loc>${location}</loc>${lastmod}${priority}</url>`;
    })
    .join('\n');

  return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${urls}
</urlset>
`;
}

function getPagePriority (route: string): string {
  if (route === '/' || route === '/index') return '1.0';
  const depth = route.split('/').filter(Boolean).length;

  if (depth === 1) return '0.8';

  return '0.6';
}
