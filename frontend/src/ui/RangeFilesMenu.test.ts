import { beforeEach, expect, test, vi } from "vitest";
import { createSSRApp, h } from "vue";
import { renderToString } from "vue/server-renderer";

import RangeFilesMenu from "./RangeFilesMenu.vue";

const dropdown = vi.hoisted(() => ({ open: false }));

// vi.mock is hoisted above the file's imports (vitest "vi.mock"), so its factory imports vue itself.
vi.mock("./useDropdownMenu", async () => {
  const { shallowRef } = await import("vue");
  return {
    useDropdownMenu: () => ({
      openFor: shallowRef(dropdown.open ? "files" : null),
      above: shallowRef(false),
      toggle: async () => undefined,
      close: async () => undefined,
      menuKey: () => undefined,
    }),
  };
});

beforeEach(() => {
  dropdown.open = false;
});

function render(paths: readonly string[]): Promise<string> {
  return renderToString(createSSRApp({ render: () => h(RangeFilesMenu, { paths }) }));
}

function item(html: string): string {
  const start = html.indexOf('role="menuitem"');
  if (start === -1) {
    throw new Error("the menu has no item");
  }
  return html.slice(html.lastIndexOf("<button", start), html.indexOf("</button>", start));
}

test("closed, the ⋮ opener is labelled More actions and announces a menu, with no menu rendered", async () => {
  const html = await render(["src/a.ts"]);

  expect(html).toContain('title="More actions"');
  expect(html).toContain('aria-label="More actions"');
  expect(html).toContain('aria-haspopup="menu"');
  expect(html).toContain('aria-expanded="false"');
  expect(html).not.toContain('role="menu"');
});

test("open with paths left, the one item reads Copy unreviewed paths and is enabled, without a title", async () => {
  dropdown.open = true;
  const html = await render(["src/a.ts", "b.ts"]);

  expect(html).toContain('aria-expanded="true"');
  expect(html.match(/role="menuitem"/gu)).toHaveLength(1);
  expect(item(html)).toContain('aria-disabled="false"');
  expect(item(html)).not.toContain("title=");
  expect(item(html)).toContain("Copy unreviewed paths");
});

test("open with every file reviewed, the item is disabled and its title says so", async () => {
  dropdown.open = true;
  const html = await render([]);

  expect(item(html)).toContain('aria-disabled="true"');
  expect(item(html)).toContain('title="Every file is reviewed"');
  expect(item(html)).toContain("Copy unreviewed paths");
});
