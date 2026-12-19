/**
 * AJ-E805 (0.4.5, idle CPU): the shell's lists are read again on every
 * change of sessions or conversations (every few seconds with sessions at
 * work); an answer equal to the one shown keeps its identity, so nothing
 * that reads it draws again. It set new arrays every time.
 */
import { act, cleanup, renderHook, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { useAppData } from "./use-app-data";
import * as instancesIpc from "../lib/ipc/instances";
import * as projectsIpc from "../lib/ipc/project-folders";
import { instance, project } from "../test/fixtures";

afterEach(cleanup);

it("an equal answer keeps each list's identity", async () => {
  const { result } = renderHook(() => useAppData({ kind: "none" }, () => {}));
  await waitFor(() => expect(result.current.loaded).toBe(true));
  const { projects, sessions, accounts, profiles, freshness } = result.current;
  await act(async () => {
    await result.current.refresh();
  });
  expect(result.current.projects).toBe(projects);
  expect(result.current.sessions).toBe(sessions);
  expect(result.current.accounts).toBe(accounts);
  expect(result.current.profiles).toBe(profiles);
  expect(result.current.freshness).toBe(freshness);
});

/** 0.5.11: whether a session is on the rail is the backend's one rule
 * (`sessions::shown`), served on each row as `unlisted`; the rail reads
 * that and works nothing out itself. A row the backend lists stays, even
 * archived or in a forgotten project (the backend said why not, or that
 * it's back); a row it doesn't list leaves, whatever else it says. */
it("the rail lists what the backend lists: its served unlisted, no rule of its own", async () => {
  const listed = instance({ id: "listed" });
  const archivedButListed = instance({ id: "archived-but-listed", lifecycle: "archived" });
  const forgottenButListed = instance({ id: "forgotten-but-listed", project_id: "proj-gone" });
  const unlisted = instance({ id: "unlisted", unlisted: "archived; History keeps it" });
  const inForgotten = instance({ id: "in-a-forgotten-project", unlisted: "its project is forgotten; History keeps it" });
  const rows = [listed, archivedButListed, forgottenButListed, unlisted, inForgotten];
  const read = vi.spyOn(instancesIpc, "instancesList").mockResolvedValue(rows);
  const projects = vi.spyOn(projectsIpc, "projectsList").mockResolvedValue([project({ id: "proj-gone", forgotten: true })]);
  try {
    const { result } = renderHook(() => useAppData({ kind: "none" }, () => {}));
    await waitFor(() => expect(result.current.sessions).toHaveLength(rows.length));
    expect(result.current.railSessions.map((row) => row.id)).toEqual(["listed", "archived-but-listed", "forgotten-but-listed"]);
  } finally {
    read.mockRestore();
    projects.mockRestore();
  }
});
