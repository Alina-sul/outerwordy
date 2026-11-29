/**
 * The first message of a session that turns an idea from a chat into a new project. The pasted
 * text goes in as-is; the instructions ask Claude to plan before any code, following the team's
 * new-project rules, and to register the folder so the project shows in Apps.
 * @param idea what the person pasted: a ChatGPT conversation, a prompt or a few lines
 * @returns the message the session starts with
 */
export function ideaPrompt(idea: string): string {
  return `I want to start a new project from an idea I worked out in a chat. Everything between the
lines below is what I pasted from that chat.

Start planning it with me. Do not write code yet.
1. Tell me in a few lines what you understand the project to be, and ask only the questions whose
   answers change the plan.
2. Propose a name and a folder for it, next to my other projects, and follow the team's
   new-project rules (/start-project, then /plan-project).
3. Once the folder exists, run \`ow add <folder>\` so the project shows in Outerwordy.

---
${idea.trim()}
---`;
}
