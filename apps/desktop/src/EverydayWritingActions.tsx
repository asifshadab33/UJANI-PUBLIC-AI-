type Props = { onChoose: (prompt: string) => void };

const actions = [
  { label: "Improve grammar", prompt: "Correct grammar and spelling. Preserve my meaning and facts; do not add unsupported information.\n\n[paste your text here]" },
  { label: "Professional rewrite", prompt: "Rewrite in a clear professional tone. Preserve facts, names, dates and commitments; do not invent details.\n\n[paste your text here]" },
  { label: "Draft an email", prompt: "Draft a concise email using only facts I provide. Leave placeholders for missing details rather than inventing them.\n\nPurpose and key points: [describe here]" },
  { label: "Summarise", prompt: "Summarise the text into key points. Separate facts from interpretation and do not introduce new claims.\n\n[paste your text here]" },
  { label: "Explain simply", prompt: "Explain the material in plain language while preserving qualifications. Identify ambiguity rather than guessing.\n\n[paste your text here]" },
  { label: "Translate", prompt: "Translate into [target language]. Preserve names, numbers, dates and formatting. Do not summarise or add information.\n\n[paste your text here]" },
];

export default function EverydayWritingActions({ onChoose }: Props) {
  return <section aria-labelledby="everyday-writing-title" className="everyday-writing-actions">
    <h2 id="everyday-writing-title" className="everyday-writing-actions__title">Everyday writing shortcuts</h2>
    <p className="everyday-writing-actions__intro">Choose a template to fill the task prompt, then review and edit it. To generate a response, explicitly use the separate “Run real local AI with Ollama” action in the local model panel.</p>
    <div className="everyday-writing-actions__buttons">
      {actions.map((action) => <button key={action.label} type="button" onClick={() => onChoose(action.prompt)}>{action.label}</button>)}
    </div>
    <p className="everyday-writing-actions__footnote">Templates never submit tasks or enable cloud access. The Ollama action uses an installed local model in Fortress or Smart mode; any separate cloud assistance requires its own explicit approval.</p>
  </section>;
}
