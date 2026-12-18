/**
 * The skeleton kit (the standing loading rule, 2026-12-18): every panel,
 * card, chart, list or tile that waits on data draws its skeleton from
 * here, shaped like its real content, with the shared shimmer; never a
 * bare "—" or a lone "Loading…". docs/design/DESIGN-SYSTEM.md §4.13 has
 * the rule; tests/bundle/loading-looks.test.ts guards it.
 */
export { Bar, Bone, ButtonBone, Dot, IconBone, Line, NumberBone, Pill, TextBone, TextLines, type TextSize } from "./Bones";
export { CardSkeleton, RowBones, TableSkeleton, type SkeletonColumn } from "./Blocks";
export { ChartSkeleton, DonutSkeleton, GaugeBones, HeatmapSkeleton, LanesSkeleton, LegendSkeleton, RingBone, SparkSkeleton, StatTileBones, ghostValues } from "./Charts";
export { BusyLine, SkeletonRegion, SlowNote } from "./Region";
