/**
 * The skeleton kit (the standing loading rule, 2026-12-18): every panel,
 * card, chart, list or tile that waits on data draws its skeleton from
 * here, shaped like its real content, with the shared shimmer; never a
 * bare "—" or a lone "Loading…". docs/design/DESIGN-SYSTEM.md §4.13 has
 * the rule; tests/bundle/loading-looks.test.ts guards it.
 */
export { Bar, Bone, ButtonBone, Dot, IconBone, Line, NumberBone, Pill, TextBone, TextLines } from "./Bones";
export { FieldRowsSkeleton, RowBones, TableSkeleton } from "./Blocks";
export { ChartSkeleton, DonutSkeleton, GaugeBones, HeatmapSkeleton, LanesSkeleton, LegendSkeleton, SparkSkeleton } from "./Charts";
export { BusyLine, SkeletonRegion, SlowNote } from "./Region";
