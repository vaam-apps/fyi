import { defineMd3Config } from "@vaam-apps/vitepress-md3/config";

// Published to the gh-pages branch by .github/workflows/docs.yml and served
// by GitHub Pages at https://vaam-apps.github.io/fyi/. DOCS_BASE overrides
// the path (`||`, not `??`: an empty value means "use the default").
const base = process.env.DOCS_BASE || "/fyi/";
const repo = "https://github.com/vaam-apps/fyi";

export default defineMd3Config({
  base,
  lang: "en",
  title: "vym.fyi",
  titleTemplate: ":title · vym.fyi",
  description:
    "A tiny, API-only, multi-tenant URL shortener written in Rust.",
  cleanUrls: true,
  // Pages for agents (*.agent.md) are read in the repository, not on the site.
  srcExclude: ["**/*.agent.md"],
  lastUpdated: true,
  // A link to a page that does not exist fails the build.
  ignoreDeadLinks: false,
  head: [["link", { rel: "icon", type: "image/svg+xml", href: `${base}logo.svg` }]],

  themeConfig: {
    md3: {
      style: "expressive",
      seed: "#0b7285",
    },

    logo: "/logo.svg",

    nav: [
      { text: "Developer guide", link: "/README" },
      { text: "Architecture", link: "/architecture/" },
      { text: "All vaam-apps docs", link: "https://vaam-apps.github.io/vitepress-md3/projects/" },
    ],

    sidebar: [
      {
        text: "vym.fyi",
        items: [
          { text: "Overview", link: "/" },
          { text: "Developer guide", link: "/README" },
          { text: "CLI and config.yaml", link: "/cli-and-config" },
          { text: "Metrics and observability", link: "/metrics" },
          { text: "Architecture (arc42)", link: "/architecture/" },
        ],
      },
      {
        text: "Architecture",
        collapsed: true,
        items: [
          { text: "1. Introduction and goals", link: "/architecture/01-introduction-and-goals" },
          { text: "2. Constraints", link: "/architecture/02-constraints" },
          { text: "3. Context and scope", link: "/architecture/03-context-and-scope" },
          { text: "4. Solution strategy", link: "/architecture/04-solution-strategy" },
          { text: "5. Building blocks", link: "/architecture/05-building-block-view" },
          { text: "6. Runtime", link: "/architecture/06-runtime-view" },
          { text: "7. Deployment", link: "/architecture/07-deployment-view" },
          { text: "8. Cross-cutting concepts", link: "/architecture/08-crosscutting-concepts" },
          { text: "12. Glossary", link: "/architecture/12-glossary" },
        ],
      },
    ],

    outline: { level: [2, 3] },
    search: { provider: "local" },
    socialLinks: [{ icon: "github", link: repo }],
    editLink: {
      pattern: `${repo}/edit/main/docs/:path`,
      text: "Edit this page on GitHub",
    },
    footer: {
      message: "Released under the MIT License.",
    },
  },
});
