import { renderMarkdown } from "../../src/lib/markdown";

const container = document.querySelector("#rendered");
if (!container) throw new Error("Missing markdown test container");

container.innerHTML = renderMarkdown(`# Release v1.2.3

Some **bold** and *italic* text with \`inline_code\`, a [release link](https://example.com/release), and a [bad link](javascript:alert(1)).

> A quoted note

- First bullet
- Second bullet

1. Step one
2. Step two

\`\`\`bash
echo "<script>document.body.dataset.pwned = 'yes'</script>"
\`\`\`

---

<script>document.body.dataset.pwned = 'yes'</script>
<img src="x" onerror="document.body.dataset.pwned = 'yes'">
`);
