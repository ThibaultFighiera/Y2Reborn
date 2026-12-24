# Translating the Reborn interface

A language is one text file of `English<TAB>translation` lines. No screen and no code changes.
A language is a file you drop on the player; `assets/languages/template.tsv` lists every text to translate.
`assets/languages/fr.tsv` is a complete example (French). No language is compiled into the player,
so adding or fixing one never needs a new build.

## Make a language

1. Get the template: `python3 tools/lang/lang_check.py template > cs.tsv` (or copy `assets/languages/template.tsv`).
   Every line starts as `English<TAB>English`, so nothing disappears while you work.
2. Edit the first line: `# Name: Čeština` (the name, written in that language; it is what the Language setting shows).
3. Translate the **right** column only. Never change the left one: it is the exact text the player looks up.
4. Check it: `python3 tools/lang/lang_check.py check cs.tsv` lists what is missing, stale or suspect.
5. Put `cs.tsv` in a folder called `Languages` on the player's Internal Storage (or SD card), then pick the language in
   Settings. The file name is the language code. A line left as English or empty keeps the English text.

## Rules

- `{}` stands for a number and must stay in the translation (`{} songs` → `{} písní`). Order may change (`{} of {}`).
- `·` and `›` join the parts of a text; the parts are translated one by one, so keep the separators.
- Screens are small. Be short, shorter than the English if you can ("Hold Time" is 9 letters, not "Duration of long press").
- Several texts exist in two cases (`Now Playing` / `Now playing`): translate both.
- A text exactly equal to a key is translated wherever it appears, including a song titled like that. This is why
  it is wise to leave single common words (Normal, Song, Time...) and the date-edit screen in English.
- Letters missing from a skin's font are replaced by the plain letter in menus (`č` → `c`), never in song titles.

## Known limits

- **Plurals.** One form per `{} …` text. Languages with several plural forms (Czech, Polish, Russian…) need a plural rule
  in the code: not done yet. Prefer wording that does not change with the number ("Songs: {}").
- English texts change when Reborn changes; run the check after each update and fix the `stale` and `missing` lines.

## Try it

On the player: drop the file in `Languages`, next to your music folders, and pick it in Settings > System > Language.
The app reads the folder when it starts and each time the Language row is pressed, so no restart is needed. The app also reads `/usr/share/reborn/languages` (the folder an image can ship) and the folder named
by `REBORN_LANGUAGES`, for a desktop run.
`REBORN_LANG_MISSES=misses.txt` writes every text drawn without a translation. The preview renderer
(`reborn-preview`) draws every screen in one file with `REBORN_LANG=cs REBORN_LANGUAGES=the folder holding cs.tsv`.
