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
 *      "project": {"root": "/path", "stack_hints": ["next", "tailwind"]}}}
 * Output:
 *   {"system": "...",          stable per (target, domains, mode): cacheable
 *    "user": "...",            context block + transcript
 *    "domains": ["game-dev"],  1-2 domain pack ids, or ["general"]
 *    "target": "coding-agent", coding-agent | chat | image | video | music
 *    "mode": "sharpen",
 *    "max_tokens": 1200,
 *    "scores": [["game-dev", 4.0], ...],   debug: domain scores
 *    "warnings": ["..."]}                  only when user packs failed to parse
 *   or {"error": "..."} */
char *slop_build_request(const char *input_json);

/* Input:  {"said": "...", "output": "...", "domains": ["game-dev"]}
 * Output: {"terms": ["coyote time", "jump buffering"]}   max 4, most specific first */
char *slop_terms_added(const char *input_json);

/* Free a string returned above. NULL is a no-op. */
void slop_free(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* SLOPCORE_H */
