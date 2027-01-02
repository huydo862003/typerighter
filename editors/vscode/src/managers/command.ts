import {
  window,
} from 'vscode';
import type {
  LanguageClient,
} from 'vscode-languageclient/node';

// Resolve prompts in command args before sending to the LSP server
// Supports numbered select (1,2,3 or exact value), validation roundtrip, and going back to edit previous steps
export async function resolvePromptsAndExecute (
  client: LanguageClient,
  command: string,
  args: unknown[],
): Promise<void> {
  const commandArgs = args[0] as CommandArgs | undefined;

  if (!commandArgs) return;

  const prompts = commandArgs.prompts ?? [];
  const answers: Record<string, string> = {};

  let step = 0;

  while (step < prompts.length) {
    const prompt = prompts[step];
    const backHint = 0 < step ? ' (leave empty to go back)' : '';

    if (prompt.kind === 'input') {
      const value = await window.showInputBox({
        prompt: `${prompt.prompt}${backHint}`,
        value: answers[prompt.field] ?? prompt.default ?? '',
      });

      if (value === undefined) {
        if (0 < step) {
          step -= 1;
          continue;
        }

        return;
      }
      const trimmed = value.trim();

      if (trimmed === '') {
        if (0 < step) {
          step -= 1;
          continue;
        }
        void window.showWarningMessage('Value cannot be empty.');
        continue;
      }
      answers[prompt.field] = trimmed;
      step += 1;
    } else if (prompt.kind === 'select') {
      const choices = prompt.choices ?? [];
      const numbered = choices
        .map((choice, index) => `${index + 1}. ${choice}`)
        .join(', ');
      const value = await window.showInputBox({
        prompt: `${prompt.prompt} [${numbered}]${backHint}`,
        value: answers[prompt.field] ?? '',
      });

      if (value === undefined) {
        if (0 < step) {
          step -= 1;
          continue;
        }

        return;
      }
      if (value.trim() === '' && 0 < step) {
        step -= 1;
        continue;
      }
      const resolved = parseSelectAnswer(value, choices);

      if (!resolved) {
        void window.showWarningMessage(
          `Invalid choice. Enter a number (1-${choices.length}) or an exact value.`,
        );
        continue;
      }
      answers[prompt.field] = resolved;
      step += 1;
    } else {
      step += 1;
    }
  }

  for (const prompt of prompts) {
    commandArgs[prompt.field] = answers[prompt.field];
  }

  // Clear prompts before sending
  delete commandArgs.prompts;

  await client.sendRequest('workspace/executeCommand', {
    command,
    arguments: args,
  });
}

interface CommandArgs {
  prompts?: Prompt[];
  [key: string]: unknown;
}

interface Prompt {
  kind: 'input' | 'select';
  field: string;
  prompt: string;
  default?: string;
  choices?: string[];
}

// Parse a select answer: accepts 1-based index or exact choice value
function parseSelectAnswer (
  input: string,
  choices: string[],
): string | undefined {
  const trimmed = input.trim();
  const index = Number(trimmed);

  if (Number.isInteger(index) && 1 <= index && index <= choices.length) {
    return choices[index - 1];
  }

  return choices.find((choice) => choice === trimmed);
}
