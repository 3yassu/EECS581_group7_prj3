import { useEffect, useRef, useState } from 'react';
import { startListening } from '../lib/vosk';

const WAKE = 'hey chef';
const COMMANDS = [
  'next',
  'back',
  'previous',
  'repeat',
  'read step',
  'stop reading',
  'show ingredients',
  'open ingredients',
  'show relevant ingredients',
  'show step ingredients',
  'close ingredients',
  'restart timer',
  'start timer',
  'pause timer',
  'end timer',
  'stop timer',
  'show info',
  'open info',
  'close info'
] as const;
// Restrict recognition to the wake phrase and supported commands; [unk] catches other speech.
const GRAMMAR = [WAKE, ...COMMANDS, '[unk]'];
const AWAKE_MS = 6000; // set the time window for commands after the wake phrase to 6 seconds

export type RecipeVoiceCommand = (typeof COMMANDS)[number];
type VoiceStatus = 'loading' | 'listening' | 'error';

export function useRecipeVoice(onCommand: (cmd: RecipeVoiceCommand) => void) {
  const awakeUntil = useRef(0);
  // Keep the latest callback without restarting the microphone listener on rerenders.
  const onCommandRef = useRef(onCommand);
  const awakeTimeout = useRef<ReturnType<typeof setTimeout> | null>(null);
  const [status, setStatus] = useState<VoiceStatus>('loading');
  const [isAwake, setIsAwake] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    onCommandRef.current = onCommand;
  }, [onCommand]);

  useEffect(() => {
    let cancelled = false;
    let stop: (() => void) | null = null;

    startListening({
      grammar: GRAMMAR,
      onFinal: (text) => {
        const now = Date.now();
        const normalized = text.toLowerCase();
        let rest = normalized;

        // Hearing the wake phrase opens a short window for the next command.
        if (normalized.includes(WAKE)) {
          awakeUntil.current = now + AWAKE_MS;
          rest = normalized.replace(WAKE, '').trim();
          setIsAwake(true);
          if (awakeTimeout.current) clearTimeout(awakeTimeout.current);
          awakeTimeout.current = setTimeout(() => setIsAwake(false), AWAKE_MS);
        }

        if (now < awakeUntil.current) {
          // A command can follow the wake phrase in the same recognition result or arrive next.
          const cmd = COMMANDS.find((candidate) => rest.includes(candidate));
          if (cmd) {
            awakeUntil.current = 0;
            setIsAwake(false);
            if (awakeTimeout.current) clearTimeout(awakeTimeout.current);
            onCommandRef.current(cmd);
          }
        }
      },
    })
      .then((stopListening) => {
        // If the component unmounted while listening was starting, release the new listener.
        if (cancelled) {
          stopListening();
          return;
        }
        stop = stopListening;
        setStatus('listening');
      })
      .catch((err: unknown) => {
        if (cancelled) return;
        console.error('Voice start failed', err);
        setError(err instanceof Error ? err.message : String(err));
        setStatus('error');
      });

    return () => {
      cancelled = true;
      if (awakeTimeout.current) clearTimeout(awakeTimeout.current);
      // Stop microphone/audio resources when the component using this hook unmounts.
      stop?.();
    };
  }, []);

  return { status, isAwake, error };
}