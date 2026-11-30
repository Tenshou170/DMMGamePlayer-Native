import { sanitizeHtml } from "../../src/lib/html";

const container = document.querySelector("#sanitized");
if (!container) throw new Error("Missing sanitizer test container");

container.innerHTML = sanitizeHtml(`
  <strong>Safe formatting</strong>
  <p onclick="document.body.dataset.pwned = 'yes'">safe text</p>
  <img src="x" onerror="document.body.dataset.pwned = 'yes'">
  <svg><a xlink:href="javascript:document.body.dataset.pwned = 'yes'">unsafe</a></svg>
  <a href="jav&#x61;script:document.body.dataset.pwned = 'yes'">unsafe link</a>
  <script>document.body.dataset.pwned = 'yes'</script>
  <iframe src="javascript:document.body.dataset.pwned = 'yes'"></iframe>
`);
