// Page wrapper used by every content file. One call form:
//
//   #import "../utils/page.typ": page
//   #let meta = (route: "/quickstart/", label: "Quickstart",
//     title: …, summary: …, group: …, order: …)
//   #metadata(meta) <page-meta>
//   #show: page.with(..meta)
//
// The page's own `<page-meta>` dict, spread. `route` becomes `active` and
// `label` is dropped (tola-page has no use for the sidebar string); `title`,
// `summary` and `home` drive the chrome, while `group` and `order` reach the
// manifest the sidebar and README place the page from. One binding per page
// feeds both consumers — the metadata block www/generate-site-pages.sh queries
// to build the manifest, and this show rule — so a page cannot disagree with
// itself about its own route, title or summary.
//
// The seam is wrap-page's `transform-meta` hook, which rewrites the named
// arguments before tola-page ever sees them. Resolving there rather than in
// `view` is what makes the values reach BOTH consumers: the <tola-meta> block
// tola reads (title, summary) and the meta dict layout() renders the <h1>, the
// lede and the home-page branch from.

#import "site.typ": MARKDOWN

#let _resolve(meta) = {
  if "route" not in meta {
    panic(
      "page declares no route — spread its <page-meta> dict "
        + "(#show: page.with(..meta)); got: "
        + meta.keys().join(", "),
    )
  }
  let out = meta
  let route = out.remove("route")
  if "label" in out { let _ = out.remove("label") }
  out.insert("active", route)
  out
}

// typlite maps `=` to `##`. The generator turns the leading h1 into `#`.
#let _md-page(body, ..args) = {
  // typlite can merge adjacent paragraphs and falls back to HTML for terms.
  show parbreak: it => par[]
  show terms: it => list(..it.children.map(
    item => [#item.term: #item.description],
  ))
  let meta = args.named()
  html.elem("h1", meta.title)
  parbreak()
  par(meta.summary)
  body
}

#let page = if MARKDOWN { _md-page } else {
  import "../templates/tola.typ": wrap-page
  import "../templates/base.typ": base
  import "../templates/layout.typ": layout, make-head
  wrap-page(
    base: base,
    head: make-head,
    view: (body, m) => layout(body, meta: m),
    transform-meta: _resolve,
  )
}
