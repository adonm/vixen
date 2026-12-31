# Vixen Documentation

In-repo documentation site built with [Bloody](https://bloodydocs.com).

```sh
cd docs
bloody dev           # live preview at http://localhost:3000
bloody check --strict
bloody build         # writes static site + search index + llms.txt to out/
```

Pages live in `content/docs/`, static diagrams in `public/diagrams/`, and site settings in `bloody.json`.