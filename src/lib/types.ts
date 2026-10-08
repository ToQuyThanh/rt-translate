export type Settings = {
  targetLanguage: string;
  myLanguage: string;
  systemPrompt: string;
  direction: "auto" | "customer" | "mine";
  watchClipboard: boolean;
};

export type Turn = {
  id: number;
  origin: string;
  source: string;
  detectedLanguage: string;
  action: string;
  actionConfidence: number;
  languageConfidence: number;
  outputLanguage: string;
  routeKind: string;
  translation: string | null;
  skipped: boolean;
  error: string | null;
  createdMs: number;
};

export type Snapshot = {
  settings: Settings;
  history: Turn[];
  jevKeySet: boolean;
  deepseekKeySet: boolean;
};

export function languageName(code: string): string {
  switch (code) {
    case "vi":
      return "Vietnamese";
    case "en":
      return "English";
    case "zh":
      return "Chinese";
    case "ja":
      return "Japanese";
    case "ko":
      return "Korean";
    case "fr":
      return "French";
    case "th":
      return "Thai";
    case "es":
      return "Spanish";
    case "de":
      return "German";
    case "id":
      return "Indonesian";
    case "other":
      return "mixed or unknown";
    default:
      return code;
  }
}
