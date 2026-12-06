import type {
  TdBuiltResource, TdHeading,
} from '@typerighter/rpc-client';
import type {
  TypedownVaultContext,
} from '../vault-context';
import {
  postprocessHtml, renderInlineTitleHtml,
} from './postprocess';
import type {
  MarkdownHeading, PageData,
} from '@/shared';
import {
  getTdIndexTitle, getTdResourceTitle, isIndexFile,
} from '@/shared';

export interface VueRenderResult {
  /** The rendered Vue SFC string */
  vueSrc: string;
  /** Page metadata */
  pageData: PageData;
}

// Build page metadata from a resource and filepath
export async function buildPageData (
  context: TypedownVaultContext,
  resource: TdBuiltResource,
  filepath: string,
): Promise<PageData> {
  const title =
    resource.title
    || resource.label
    || (isIndexFile(filepath)
      ? getTdIndexTitle(filepath, (await context.getConfig()).siteTitle)
      : getTdResourceTitle(filepath));

  return {
    schema: resource.schema,
    schemaLabel: resource.schemaLabel,
    label: resource.label,
    icon: resource.icon,
    frontmatter: resource.header ?? {},
    headings: buildHeadingTree(resource.headings),
    title,
    titleHtml: renderInlineTitleHtml(title),
    filepath,
    fileMetadata: resource.fileMetadata,
    seoMetadata: resource.seoMetadata,
    excerpt: resource.excerpt,
    showInSearch: resource.showInSearch,
    crawlable: resource.crawlable,
  };
}

// Render a built resource to a Vue SFC string
export async function renderToVueSfc (
  context: TypedownVaultContext,
  resource: TdBuiltResource,
  filepath: string,
): Promise<VueRenderResult> {
  const html = await postprocessHtml(resource.content);
  const pageData = await buildPageData(context, resource, filepath);
  const pageDataImport = JSON.stringify(
    `@typedown/pages?resource=${encodeURIComponent(filepath)}`,
  );

  const vueSrc = [
    '<script>',
    `export { pageData } from ${pageDataImport}`,
    `export default { name: ${JSON.stringify(filepath)} }`,
    '</script>',
    '<script setup>',
    'import { watch } from \'vue\'',
    'import { useRouter } from \'typerighter/client\'',
    `import { pageData } from ${pageDataImport}`,
    'const route = useRouter().route',
    // FIXME: This is bad, should be centralized in router, but ok for now
    'watch(pageData, (data) => { route.data = data }, { immediate: true })',
    '</script>',
    // Inlined rather than bound with `v-html`: the content has to pass through the Vue compiler for custom components and their slots to resolve
    `<template><div class="typedown-content">\n${escapeVueInterpolation(html)}\n</div></template>`,
  ].join('\n');

  return {
    vueSrc,
    pageData,
  };
}

// Build a nested heading tree from a flat list
// h3 nests under the preceding h2, h4 under preceding h3, etc
function buildHeadingTree (flat: TdHeading[]): MarkdownHeading[] {
  const root: MarkdownHeading[] = [];
  const stack: MarkdownHeading[] = [];

  for (const heading of flat) {
    const node: MarkdownHeading = {
      level: heading.level,
      title: heading.title,
      titleHtml: heading.titleHtml ?? heading.title,
      slug: heading.slug,
      link: `#${heading.slug}`,
      children: [],
    };

    // Pop stack until we find a parent with a lower level
    while (0 < stack.length && heading.level <= stack[stack.length - 1].level) {
      stack.pop();
    }

    if (0 < stack.length) {
      stack[stack.length - 1].children.push(node);
    } else {
      root.push(node);
    }

    stack.push(node);
  }

  return root;
}

// The rendered HTML becomes a Vue template, so {{ ... }} would be evaluated as an expression
// Escape double curly braces so Vue's template compiler does not interpret them
// Single braces are safe in HTML text content
function escapeVueInterpolation (html: string): string {
  return html.replaceAll('{{', '&#123;&#123;').replaceAll('}}', '&#125;&#125;');
}
