# Instruksi proyek bersama

@AGENTS.md
@HANDOFF.md

Ikuti aturan dan alur CLI NgodingPakeAI di AGENTS.md. Baca catatan serah terima sebelum melanjutkan; verifikasi keadaan aktual repo dan server. Perbarui HANDOFF.md sebelum berhenti agar Codex atau sesi Claude Code berikutnya dapat meneruskan pekerjaan.

<!-- claude-reflect: learned rules (saved from the band; edit freely) -->
## Learned rules
- Never remove existing features from the main app; it must include every feature that the Chrome extension has.
- If the user has not replied for 10 minutes, push directly to main and update the version.
- Assume the project's Whisper model is large-v3 turbo, stored in the C: AppData models folder, not on E:.
- Whenever a task is finished, build and install the new update on the user's Windows laptop.
<!-- end claude-reflect -->
