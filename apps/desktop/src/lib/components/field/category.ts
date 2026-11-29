import type { ProjectView } from "$lib/types";

/** Stands for "no category" in the Apps filter; a real category is never empty. */
export const NO_CATEGORY = "";

/** The category the Apps screen shows: `null` for all, `NO_CATEGORY` for the unsorted ones. */
export type CategoryPick = string | null;

/** Whether a project belongs on screen under the picked category. */
export function inCategory(view: ProjectView, picked: CategoryPick): boolean {
  return picked === null || (view.project.category?.trim() || NO_CATEGORY) === picked;
}
