/** The writing models on offer. Only "balanced" has been tried in VoxPlume. */
export const WRITING_MODELS: Record<
  string,
  { name: string; en: string; fr: string }
> = {
  light: {
    name: "Qwen3.5 0.8B",
    en: "Light, for modest laptops",
    fr: "Léger, pour les petits portables",
  },
  balanced: {
    name: "Qwen3.5 2B",
    en: "Recommended: the one tested in VoxPlume",
    fr: "Recommandé : celui testé dans VoxPlume",
  },
  granite: { name: "Granite 4.1 3B", en: "By IBM", fr: "Par IBM" },
  ministral: { name: "Ministral 3 3B", en: "By Mistral", fr: "Par Mistral" },
  phi: { name: "Phi-4 mini", en: "By Microsoft", fr: "Par Microsoft" },
  strong: {
    name: "Qwen3.5 4B",
    en: "Stronger, needs more memory",
    fr: "Plus fort, demande plus de mémoire",
  },
  gemma: { name: "Gemma 4 E2B", en: "By Google", fr: "Par Google" },
  "gemma-large": {
    name: "Gemma 4 E4B",
    en: "By Google, for strong computers",
    fr: "Par Google, pour les ordinateurs puissants",
  },
  largest: {
    name: "Qwen3.5 9B",
    en: "The largest, for strong computers",
    fr: "Le plus grand, pour les ordinateurs puissants",
  },
};

export const gigabytes = (kb: number) => `${(kb / 1_000_000).toFixed(1)} GB`;
