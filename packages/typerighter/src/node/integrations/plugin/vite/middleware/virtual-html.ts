// Serves a virtual index.html so no physical file is needed in the vault

import type {
  IncomingMessage, ServerResponse,
} from 'node:http';
import type {
  ViteDevServer,
} from 'vite';
import type {
  TypedownPluginCache,
} from '..';
import {
  renderHtmlDocument,
} from '@/node/lib/html-template';
import {
  VIRTUAL_APP_ID,
} from '@/node/lib/constants';
import type {
  TypedownVaultContext,
} from '@/node/lib/vault-context';
import {
  getUrlPath, stripTrailingSlash,
} from '@/shared';

export function virtualHtml (
  server: ViteDevServer,
  vaultContext: TypedownVaultContext,
  cache: TypedownPluginCache,
) {
  return (
    request: IncomingMessage,
    response: ServerResponse,
    next: () => void,
  ) => {
    if (!request.url) return next();

    const urlPath = stripTrailingSlash(getUrlPath(request.url));
    const base = stripTrailingSlash(cache.basePath);

    if (urlPath.startsWith('/@') || urlPath.startsWith('/node_modules')) return next();
    if (!urlPath.startsWith(base)) return next();

    // After base prefix, pass through Vite internal and node_modules requests
    const pathAfterBase = urlPath.slice(base.length);

    if (pathAfterBase.startsWith('/@') || pathAfterBase.startsWith('/node_modules')) return next();

    // Skip static file requests (has extension), except index.html
    if (urlPath.includes('.') && !urlPath.endsWith('/index.html')) return next();

    vaultContext
      .getConfig()
      .then(async (config) => {
        const html = await server.transformIndexHtml(
          request.url ?? '',
          getDevHtml(cache, config),
        );

        response.setHeader('Content-Type', 'text/html');
        response.end(html);
      })
      .catch(() => next());
  };
}

function getDevHtml (
  cache: TypedownPluginCache,
  config: {
    siteTitle: string;
    siteDescription: string;
  },
): string {
  if (cache.devHtml !== undefined) return cache.devHtml;

  cache.devHtml = renderHtmlDocument({
    title: config.siteTitle,
    description: config.siteDescription,
    base: '/',
    ogType: 'website',
    entryScript: VIRTUAL_APP_ID,
  });

  return cache.devHtml;
}
