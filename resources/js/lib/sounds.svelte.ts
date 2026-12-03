const MUTED_KEY = 'todos:muted';

export const sound = $state({ muted: readMuted() });

let context: AudioContext | null = null;
let master: GainNode | null = null;

interface Tone {
    frequency: number;
    at?: number;
    duration?: number;
    type?: OscillatorType;
    volume?: number;
    slideTo?: number;
}

export const play = {
    add: () => chord([{ frequency: 523.25 }, { frequency: 783.99, at: 0.07 }]),
    complete: () =>
        chord([
            { frequency: 1046.5, type: 'triangle' },
            { frequency: 1318.5, type: 'triangle', at: 0.06 },
            { frequency: 1568, type: 'triangle', at: 0.12, duration: 0.35 },
        ]),
    uncomplete: () => chord([{ frequency: 659.25 }, { frequency: 493.88, at: 0.07 }]),
    remove: () => chord([{ frequency: 520, slideTo: 140, duration: 0.22, volume: 0.7 }]),
    pick: () => chord([{ frequency: 880, duration: 0.06, volume: 0.5 }]),
    drop: () =>
        chord([
            { frequency: 660, duration: 0.1, volume: 0.6 },
            { frequency: 990, at: 0.05, duration: 0.1, volume: 0.4 },
        ]),
    move: (position: number) => chord([{ frequency: 440 * 2 ** (-position / 12), duration: 0.07, volume: 0.5 }]),
    allDone: () =>
        chord(
            [523.25, 659.25, 783.99, 1046.5, 1318.5].map((frequency, index) => ({
                frequency,
                type: 'triangle' as const,
                at: index * 0.08,
                duration: 0.5,
            })),
        ),
    error: () => chord([{ frequency: 200, slideTo: 130, type: 'square', duration: 0.25, volume: 0.25 }]),
};

export function toggleMuted() {
    sound.muted = !sound.muted;

    try {
        localStorage.setItem(MUTED_KEY, sound.muted ? '1' : '0');
    } catch {
        // Storage can be blocked; the toggle still works for this visit.
    }
}

function chord(tones: Tone[]) {
    const audio = output();
    if (!audio) return;

    for (const tone of tones) schedule(audio, tone);
}

function schedule(
    { context, master }: { context: AudioContext; master: GainNode },
    { frequency, at = 0, duration = 0.18, type = 'sine', volume = 1, slideTo }: Tone,
) {
    const start = context.currentTime + at;
    const oscillator = context.createOscillator();
    const envelope = context.createGain();

    oscillator.type = type;
    oscillator.frequency.setValueAtTime(frequency, start);
    if (slideTo) oscillator.frequency.exponentialRampToValueAtTime(slideTo, start + duration);

    // A fast attack and exponential decay keep each note soft and click-free.
    envelope.gain.setValueAtTime(0.0001, start);
    envelope.gain.exponentialRampToValueAtTime(volume, start + 0.012);
    envelope.gain.exponentialRampToValueAtTime(0.0001, start + duration);

    oscillator.connect(envelope).connect(master);
    oscillator.start(start);
    oscillator.stop(start + duration + 0.02);
}

function output(): { context: AudioContext; master: GainNode } | null {
    if (sound.muted || typeof AudioContext === 'undefined') return null;

    if (!context || !master) {
        context = new AudioContext();
        master = context.createGain();
        master.gain.value = 0.12;
        master.connect(context.destination);
    }

    if (context.state === 'suspended') void context.resume();

    return { context, master };
}

function readMuted(): boolean {
    try {
        return typeof localStorage !== 'undefined' && localStorage.getItem(MUTED_KEY) === '1';
    } catch {
        return false;
    }
}
