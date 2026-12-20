/* slopcore.h: C ABI of the slopTranslate engine (Rust, libslopcore.a).
 *
 * All functions take a NUL-terminated UTF-8 JSON string and return a newly
 * allocated NUL-terminated UTF-8 JSON string. Free every returned pointer with
 * slop_free(). They never return NULL and never unwind across the boundary:
 * on any failure the result is {"error": "..."}.
 * Pure and synchronous (no network). Thread-safe.
 *
 * Link: libslopcore.a (engine/target/release). On macOS no extra system libs
 * are normally needed; if the linker asks, add -liconv.
 */
#ifndef SLOPCORE_H
#define SLOPCORE_H

#ifdef __cplusplus
extern "C" {
#endif

/* Input:
 *   {"transcript": "...",
 *    "mode": "literal" | "sharpen" | "expand",          (optional, default sharpen)
 *    "context": {                                        (optional, every field optional)
 *      "app_name": "Cursor", "bundle_id": "com.todesktop.230313mzl4w4u92",
 *      "window_title": "...", "url": "https://...", "selected_text": "...",
 *      "project": {"root": "/path", "stack_hints": ["next", "tailwind"]},
 *      "dictionary": [{"heard": "taxes", "meant": "texts"},   their fixes and terms; only the entries
 *                     {"heard": "", "meant": "Cerebras"}],    that matter for this transcript are used
 *      "unsure": [{"heard": "at work", "also": ["it worked"]}]},  stretches speech-to-text doubted,
 *                                                         with its alternatives (max 6 used)
 *    "kind": "fix",                                      (optional: force fix|tweak|redesign|build|question|message|agent; create = tweak)
 *    "recent": [{"said": "...", "output": "...",         (optional short-term memory: the last 2-3
 *                "domains": ["game-dev"], "kind": "fix",   requests in the same app within ~10 min;
 *                "age_s": 40}],                             older than 600 s is ignored)
 *    "anti_slop_open_builds": true,                      (optional, default true: tier (b) line for
 *                                                         new creative builds with the look left open)
 *    "gate": true}                                       (optional, default true: route gate; false = always
 *                                                         translate. A forced "kind" also skips the gate)
 * Output:
 *   {"system": "...",          stable per (target, domains, mode): cacheable
 *    "user": "...",            context block + transcript
 *    "domains": ["game-dev"],  1-2 domain pack ids, or ["general"]
 *    "target": "coding-agent", coding-agent | chat | image | video | music
 *    "mode": "sharpen",
 *    "max_tokens": 1200,
 *    "kind": "fix",            detected request kind (the model may overrule it)
 *    "precision": false,       true when the user asked for values: numbers stay in
 *    "anti_slop": "none",      none | explicit | open_build
 *    "follow_up": false,       true when recent[] was used (sticky domains, <previous> block)
 *    "scores": [["game-dev", 4.0], ...],   debug: domain scores
 *    "warnings": ["..."],                  only when user packs failed to parse
 *    "route": "translate",     as_said: nothing to translate or fix ("1, 2, 3", "yes", a lone name):
 *                              paste "as_said" and make no model call.
 *                              clean: a statement, no ask: mode is forced to literal (grammar only).
 *                              translate: as before.
 *    "route_reason": "ask: verb \"make\"",   why (logs, evals)
 *    "as_said": "1, 2, 3",     only on as_said: the local cleanup to paste
 *    "asks": true}             an explicit ask was heard; pass it to slop_check
 *   or {"error": "..."} */
char *slop_build_request(const char *input_json);

/* Input:  {"said": "...", "output": "...", "domains": ["game-dev"]}
 * Output: {"terms": ["coyote time", "jump buffering"]}   max 4, most specific first */
char *slop_terms_added(const char *input_json);

/* Learn from the person's own fix of a paste.
 * Input:  {"pasted": "what was pasted", "now": "the text field's value now"}
 * Output: {"fixes": [{"heard": "taxes", "meant": "texts"}]}   word swaps that sound alike, inside the
 *         paste, at most 3; [] when nothing was fixed, it can't be found, or it was rewritten. */
char *slop_learn(const char *input_json);

/* Pre-paste guard. Pure, well under 1 ms.
 * Input:  {"said": "...", "output": "...", "kind": "fix", "mode": "sharpen",
 *          "precision": false,            (optional: pass the build output's value)
 *          "context": "selected text...", (optional: names and numbers in it count as said)
 *          "asks": true}                  (optional, from the build output: false makes an output that turns the
 *                                          words into a request or question, or runs far longer, fail with issues
 *                                          starting "Nothing was asked here"; after the retry, fall back to clean)
 * Output: {"ok": true, "issues": []}  or  {"ok": false, "issues": ["Remove the invented number 150: ..."]}
 * Each issue is written as a correction: on failure, send the issues back once as a user turn
 * after the model's answer and paste the revised text. */
char *slop_check(const char *input_json);

/* Slop score of a transcript (personality features, weekly Slop Report). Pure, well under 1 ms.
 * Input:  {"said": "yo chat, the sword is so bad bro"}
 * Output: {"score": 0-100,                   weighted share of words that are slop
 *          "fillers": {"like": 3, "bro": 1},  normalized phrase -> count (repeats not listed)
 *          "removed_words": 7,               words covered by spans
 *          "spans": [{"start": 0, "end": 7, "kind": "audience"}]}
 * start/end are UTF-8 *character* offsets into said (end exclusive), sorted by start.
 * kind: filler | restart | repeat | audience | swear | hype | vague (vague counts half). */
char *slop_score(const char *input_json);

/* Free a string returned above. NULL is a no-op. */
/* Tidy the model's text before pasting it (capitalize sentence starts, collapse doubled and trailing
 * spaces, drop duplicate music tags; code in backticks untouched):
 *   {"text": "...", "target": "coding-agent", "plus": "line"} -> {"text": "..."} */
char *slop_tidy(const char *input_json);

void slop_free(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* SLOPCORE_H */
