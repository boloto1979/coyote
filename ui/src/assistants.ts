export type Assistant = "claude" | "antigravity";

export const ASSISTANTS: Record<Assistant, { name: string; command: string }> = {
  claude: { name: "Claude", command: "claude" },
  antigravity: { name: "Antigravity", command: "agy" },
};

export const ASSISTANT_CHOICES = Object.keys(ASSISTANTS) as Assistant[];
