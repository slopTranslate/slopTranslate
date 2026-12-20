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
