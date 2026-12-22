const ERRORS: Record<string, string> = {
  invalid_address: "Esse endereço não parece válido.",
  no_feed: "Esse site não oferece RSS nem Atom, então não dá para acompanhar.",
  unreachable: "Não consegui acessar esse site.",
  timeout: "O site demorou demais para responder.",
  too_large: "A resposta do site é grande demais.",
  duplicate_site: "Esse site já está na lista.",
  not_found: "Esse item não existe mais.",
  open_failed: "Não consegui abrir o navegador.",
  autostart_failed: "Não consegui mudar o início com o PC.",
  blocked: "O site bloqueou a leitura. Use Abrir.",
  no_text: "Não achei texto para ler nessa página. Use Abrir.",
  narrator_missing: "O Ouvir precisa do Claude instalado neste PC.",
  narrator_login: "Entre no Claude: rode claude no terminal e faça login.",
  narrator_limit: "O limite do seu plano do Claude acabou por enquanto.",
  narrator_failed: "O Claude não conseguiu contar essa matéria. Tente de novo.",
  voice_missing: "A voz ainda não está instalada neste PC.",
  voice_failed: "Não consegui gerar a voz. Tente de novo.",
  playback_failed: "Não consegui tocar o áudio.",
  offline: "Sem internet. A lista anterior continua aqui.",
};

export function errorMessage(error: unknown): string {
  const code = String(error);
  if (code.startsWith("status:")) {
    return `O site respondeu com erro ${code.slice("status:".length)}.`;
  }
  return ERRORS[code] ?? "Algo deu errado. Tente de novo.";
}

export function publishedLabel(value: string | null): string {
  if (!value) return "Sem data";
  const date = new Date(value);
  const today = new Date();
  const yesterday = new Date();
  yesterday.setDate(today.getDate() - 1);
  if (date.toDateString() === today.toDateString()) return "Hoje";
  if (date.toDateString() === yesterday.toDateString()) return "Ontem";
  return date.toLocaleDateString("pt-BR", {
    day: "numeric",
    month: "short",
    year: date.getFullYear() === today.getFullYear() ? undefined : "numeric",
  });
}
