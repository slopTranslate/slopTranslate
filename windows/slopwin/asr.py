"""Push-to-talk speech recognition: Nemotron streaming (sherpa-onnx, CPU, int8), the model Echomic uses.

begin() starts a fresh stream, feed() takes 16 kHz float32 audio while the key is held and returns the
words so far (for the pill), finish() pads the tail so the last word is let go and returns the final text.
"""
import numpy as np
import sherpa_onnx

RATE = 16000
TAIL_PAD_S = 0.4


class PushToTalk:
    def __init__(self, model_dir, threads=2):
        d = str(model_dir)
        self.rec = sherpa_onnx.OnlineRecognizer.from_transducer(
            tokens=f"{d}/tokens.txt", encoder=f"{d}/encoder.int8.onnx",
            decoder=f"{d}/decoder.int8.onnx", joiner=f"{d}/joiner.int8.onnx",
            num_threads=threads, decoding_method="greedy_search")
        self.stream = None

    def begin(self, preroll=None):
        self.stream = self.rec.create_stream()
        if preroll is not None and len(preroll):
            self.feed(preroll)

    def feed(self, samples):
        if self.stream is None:
            return ""
        self.stream.accept_waveform(RATE, np.asarray(samples, dtype=np.float32))
        while self.rec.is_ready(self.stream):
            self.rec.decode_stream(self.stream)
        return self.text()

    def text(self):
        return self.rec.get_result(self.stream).strip() if self.stream is not None else ""

    def finish(self):
        if self.stream is None:
            return ""
        self.feed(np.zeros(int(TAIL_PAD_S * RATE), dtype=np.float32))
        self.stream.input_finished()
        while self.rec.is_ready(self.stream):
            self.rec.decode_stream(self.stream)
        text = self.text()
        self.stream = None
        return text

    def cancel(self):
        self.stream = None


def transcribe_file(model_dir, wav_path, threads=2):
    """For tests: run a WAV through the same push-to-talk path in 100 ms blocks."""
    import wave
    with wave.open(str(wav_path)) as w:
        rate, data = w.getframerate(), w.readframes(w.getnframes())
    audio = np.frombuffer(data, dtype=np.int16).astype(np.float32) / 32768.0
    if rate != RATE:
        audio = np.interp(np.arange(0, len(audio), rate / RATE), np.arange(len(audio)), audio).astype(np.float32)
    ptt = PushToTalk(model_dir, threads)
    ptt.begin()
    for i in range(0, len(audio), RATE // 10):
        ptt.feed(audio[i:i + RATE // 10])
    return ptt.finish()


class CloudPushToTalk:
    """Same interface, but the audio is sent to Groq's Whisper when the key is let go (nothing runs on this PC).

    The vocabulary prompt nudges Whisper towards the names people say to coding and media tools.
    """
    URL = "https://api.groq.com/openai/v1/audio/transcriptions"
    VOCAB = ("Claude Code, Cursor, Codex, Claude, ChatGPT, Groq, Gemini, Midjourney, Suno, Roblox, Luau, subagents, "
             "repo, git, commit, PR, API, CLI, React, Tailwind, Next.js, TypeScript, Python, Rust.")

    def __init__(self, key, models=("whisper-large-v3-turbo", "whisper-large-v3"), language="en"):
        """models: tried in order; a rate limit (429) on one moves to the next (each has its own daily cap)."""
        self.key, self.models, self.language = key, list(models), language
        self.chunks = None
        self.used = None

    def begin(self, preroll=None):
        self.chunks = [] if preroll is None or not len(preroll) else [np.asarray(preroll, dtype=np.float32)]

    def feed(self, samples):
        if self.chunks is not None:
            self.chunks.append(np.asarray(samples, dtype=np.float32))
        return ""

    def cancel(self):
        self.chunks = None

    def take(self):
        """Hand over the recorded audio (call on the audio thread), then transcribe() it elsewhere."""
        audio = np.concatenate(self.chunks) if self.chunks else np.zeros(0, dtype=np.float32)
        self.chunks = None
        return audio

    def transcribe(self, audio, timeout=15):
        import urllib.error
        if len(audio) < RATE * 0.3:
            return ""
        for i, model in enumerate(self.models):
            try:
                text = self._transcribe(audio, model, timeout)
                self.used = model
                return text
            except urllib.error.HTTPError as e:
                if e.code != 429 or i == len(self.models) - 1:
                    raise RuntimeError(f"{model}: HTTP {e.code} {e.read()[:200].decode('utf-8', 'replace')}") from None

    def _transcribe(self, audio, model, timeout):
        import io, json, urllib.request, uuid, wave
        buf = io.BytesIO()
        with wave.open(buf, "wb") as w:
            w.setnchannels(1); w.setsampwidth(2); w.setframerate(RATE)
            w.writeframes((np.clip(audio, -1, 1) * 32767).astype(np.int16).tobytes())
        b = uuid.uuid4().hex
        fields = {"model": model, "response_format": "json", "temperature": "0", "prompt": self.VOCAB}
        if self.language:
            fields["language"] = self.language
        body = b"".join(f'--{b}\r\nContent-Disposition: form-data; name="{k}"\r\n\r\n{v}\r\n'.encode() for k, v in fields.items())
        body += (f'--{b}\r\nContent-Disposition: form-data; name="file"; filename="a.wav"\r\n'
                 f"Content-Type: audio/wav\r\n\r\n").encode() + buf.getvalue() + f"\r\n--{b}--\r\n".encode()
        req = urllib.request.Request(self.URL, data=body, headers={
            "Authorization": f"Bearer {self.key}", "Content-Type": f"multipart/form-data; boundary={b}",
            "User-Agent": "slopTranslate-windows"})
        with urllib.request.urlopen(req, timeout=timeout) as r:
            return json.load(r).get("text", "").strip()
