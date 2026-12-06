import { Model, type Model as VoskModel } from "vosk-browser";

const MODEL_URL = '/models/vosk-model-small-en-us-0.15.tar.gz';

// Share one model load across callers instead of downloading and initializing it repeatedly.
let modelPromise: Promise<VoskModel> | null = null;

export function loadModel() {
  if (!modelPromise) {
    const model = new Model(MODEL_URL);
    modelPromise = new Promise<VoskModel>((resolve, reject) => {
      model.on('load', (message) => {
        if ('result' in message && message.result) {
          resolve(model);
        } else {
          reject(new Error('Vosk failed to load the speech model.'));
        }
      });
      model.on('error', (message) => {
        if ('error' in message) reject(new Error(message.error));
      });
    }).catch((error: unknown) => {
      // Allow a later call to retry if loading failed.
      model.terminate();
      modelPromise = null;
      throw error;
    });
  }
  return modelPromise;
}

// Start listening to the microphone and feed audio to Vosk for speech recognition.
type Handlers = {
    onPartial?: (text: string) => void;
    onFinal?: (text: string) => void;
    grammar?: string[];
};

type PartialResultMessage = { result: { partial: string } };
type FinalResultMessage = { result: { text: string } };

export async function startListening({ onPartial, onFinal, grammar }: Handlers) {
  const model = await loadModel();

  // Request one microphone channel and use browser audio processing to clean it up.
  const stream = await navigator.mediaDevices.getUserMedia({
    audio: { echoCancellation: true, noiseSuppression: true, channelCount: 1 },
  });

  const audioContext = new AudioContext();
  await audioContext.resume();

  // Pass the optional command grammar to Vosk so it can prioritize expected phrases.
  const recognizer = grammar
  ? new model.KaldiRecognizer(audioContext.sampleRate, JSON.stringify(grammar))
  : new model.KaldiRecognizer(audioContext.sampleRate);

  // Partial results update while the speaker is talking; final results are complete phrases.
  recognizer.on('partialresult', (msg) => {
    onPartial?.((msg as PartialResultMessage).result.partial);
  });
  recognizer.on('result', (msg) => {
    const text = (msg as FinalResultMessage).result.text;
    if (text) onFinal?.(text);
  });

  const source = audioContext.createMediaStreamSource(stream);
  // Feed microphone audio to Vosk in small buffers as they are captured.
  const processor = audioContext.createScriptProcessor(4096, 1, 1);
  processor.onaudioprocess = (e) => {
    try {
      recognizer.acceptWaveform(e.inputBuffer);
    } catch (err) {
      console.error('acceptWaveform failed', err);
    }
  };

  source.connect(processor);
  processor.connect(audioContext.destination);

  return () => {
    // Release every resource started above when the caller stops listening.
    processor.disconnect();
    source.disconnect();
    stream.getTracks().forEach((t) => t.stop());
    audioContext.close();
    recognizer.remove();
  };
}
