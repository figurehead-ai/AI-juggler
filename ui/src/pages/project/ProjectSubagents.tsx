/**
 * 0.3 — a project's Subagents tab (AJ-E1520): every subagent its newest
 * sessions started, as a session's Subagents tab shows them — what's
 * working now, what finished by day, what it cost, each session a row
 * with what it started in a tree under it; a subagent's own page one
 * click away. The view and its data are the subagents feature's
 * (`pages/subagents/ProjectSubagentsView`); the backend finds the
 * project's sessions itself, so `sessions` isn't needed here.
 */
import type { JSX } from "react";
import type { InstanceInfo } from "../../types/generated/InstanceInfo";
import type { ProjectInfo } from "../../types/generated/ProjectInfo";
import { ProjectSubagentsView } from "../subagents/ProjectSubagentsView";

export function ProjectSubagents({ project }: { project: ProjectInfo; sessions?: InstanceInfo[] }): JSX.Element {
  return <ProjectSubagentsView projectId={project.id} />;
}
