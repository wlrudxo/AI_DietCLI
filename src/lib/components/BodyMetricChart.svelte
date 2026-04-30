<script lang="ts">
  interface WeightSeriesItem {
    measuredDate: string;
    weight: number;
    skeletalMuscleMass: number | null;
    bodyFatPercentage: number | null;
  }

  type MetricKey = 'weight' | 'skeletalMuscleMass' | 'bodyFatPercentage';

  const CHART_WIDTH = 320;
  const CHART_HEIGHT = 140;
  const CHART_PADDING_LEFT = 40;
  const CHART_PADDING_RIGHT = 16;
  const CHART_PADDING_Y = 20;

  let {
    series,
    title,
    unit,
    metric,
    strokeColor,
    legendClass
  }: {
    series: WeightSeriesItem[];
    title: string;
    unit: string;
    metric: MetricKey;
    strokeColor: string;
    legendClass: string;
  } = $props();

  let hoverIndex = $state<number | null>(null);

  function getValue(item: WeightSeriesItem): number | null {
    return item[metric];
  }

  function formatDateShort(dateStr: string): string {
    const date = new Date(dateStr);
    return `${date.getMonth() + 1}/${date.getDate()}`;
  }

  function getSeriesValues(): number[] {
    return series
      .map((item) => getValue(item))
      .filter((value): value is number => value !== null && !Number.isNaN(value));
  }

  function getSeriesRange() {
    const values = getSeriesValues();
    if (values.length === 0) return { min: 0, max: 1 };
    const min = Math.min(...values);
    const max = Math.max(...values);
    const padding = Math.max((max - min) * 0.1, 0.5);
    return { min: min - padding, max: max + padding };
  }

  function getSeriesDayOffsets(): number[] {
    if (series.length === 0) {
      return [];
    }

    const firstDate = new Date(series[0].measuredDate);
    return series.map((item) => {
      const date = new Date(item.measuredDate);
      return (date.getTime() - firstDate.getTime()) / (1000 * 60 * 60 * 24);
    });
  }

  function getScaledX(offset: number) {
    const usableWidth = CHART_WIDTH - CHART_PADDING_LEFT - CHART_PADDING_RIGHT;
    const offsets = getSeriesDayOffsets();
    const maxOffset = offsets.length > 0 ? offsets[offsets.length - 1] : 0;
    if (maxOffset <= 0) {
      return CHART_PADDING_LEFT + usableWidth / 2;
    }
    return CHART_PADDING_LEFT + (offset / maxOffset) * usableWidth;
  }

  function scaleY(value: number, range: { min: number; max: number }) {
    const span = range.max - range.min || 1;
    return CHART_PADDING_Y + (range.max - value) / span * (CHART_HEIGHT - CHART_PADDING_Y * 2);
  }

  function buildSegments(range: { min: number; max: number }) {
    const points = [];
    let current: string[] = [];
    const offsets = getSeriesDayOffsets();

    series.forEach((item, idx) => {
      const value = getValue(item);
      if (value === null || Number.isNaN(value)) {
        if (current.length) {
          points.push(current.join(' '));
          current = [];
        }
        return;
      }

      const x = getScaledX(offsets[idx] ?? 0);
      const y = scaleY(value, range);
      current.push(`${x},${y}`);
    });

    if (current.length) {
      points.push(current.join(' '));
    }

    return points;
  }

  function getPoint(idx: number, range: { min: number; max: number }) {
    const value = getValue(series[idx]);
    if (value === null || Number.isNaN(value)) return null;
    const offsets = getSeriesDayOffsets();
    const x = getScaledX(offsets[idx] ?? 0);
    const y = scaleY(value, range);
    return { x, y, value };
  }

  function calculateTrendLine(range: { min: number; max: number }): string | null {
    const points: { x: number; y: number }[] = [];
    const offsets = getSeriesDayOffsets();

    series.forEach((item, idx) => {
      const value = getValue(item);
      if (value !== null && !Number.isNaN(value)) {
        points.push({ x: offsets[idx] ?? 0, y: value });
      }
    });

    if (points.length < 2) return null;

    const n = points.length;
    const sumX = points.reduce((acc, p) => acc + p.x, 0);
    const sumY = points.reduce((acc, p) => acc + p.y, 0);
    const sumXY = points.reduce((acc, p) => acc + p.x * p.y, 0);
    const sumX2 = points.reduce((acc, p) => acc + p.x * p.x, 0);

    const denominator = n * sumX2 - sumX * sumX;
    if (denominator === 0) return null;

    const slope = (n * sumXY - sumX * sumY) / denominator;
    const intercept = (sumY - slope * sumX) / n;
    const startX = points[0].x;
    const endX = points[points.length - 1].x;
    const startY = slope * startX + intercept;
    const endY = slope * endX + intercept;

    return `${getScaledX(startX)},${scaleY(startY, range)} ${getScaledX(endX)},${scaleY(endY, range)}`;
  }

  function calculateDailyTrend(): number | null {
    const validPoints = series
      .map((item) => {
        const value = getValue(item);
        if (value === null || Number.isNaN(value)) return null;
        return { value, date: new Date(item.measuredDate) };
      })
      .filter((point): point is { value: number; date: Date } => point !== null);

    if (validPoints.length < 2) return null;

    const firstDate = validPoints[0].date;
    const points = validPoints.map((point) => ({
      x: (point.date.getTime() - firstDate.getTime()) / (1000 * 60 * 60 * 24),
      y: point.value
    }));

    const n = points.length;
    const sumX = points.reduce((acc, p) => acc + p.x, 0);
    const sumY = points.reduce((acc, p) => acc + p.y, 0);
    const sumXY = points.reduce((acc, p) => acc + p.x * p.y, 0);
    const sumX2 = points.reduce((acc, p) => acc + p.x * p.x, 0);

    const denominator = n * sumX2 - sumX * sumX;
    if (denominator === 0) return null;

    return (n * sumXY - sumX * sumY) / denominator;
  }

  function getYLabels(range: { min: number; max: number }): { value: number; y: number }[] {
    const mid = (range.max + range.min) / 2;
    return [
      { value: range.max, y: scaleY(range.max, range) },
      { value: mid, y: scaleY(mid, range) },
      { value: range.min, y: scaleY(range.min, range) }
    ];
  }

  function formatAxisValue(val: number): string {
    return val % 1 === 0 ? val.toString() : val.toFixed(1);
  }

  function formatTrend(value: number | null): string {
    if (value === null) return '-';
    const sign = value >= 0 ? '+' : '';
    return `${sign}${value.toFixed(3)} ${unit}/일`;
  }

  function handleChartMove(event: MouseEvent) {
    if (!series.length) return;

    const target = event.currentTarget as HTMLElement;
    const rect = target.getBoundingClientRect();
    const scale = rect.width / CHART_WIDTH;
    const paddingLeft = CHART_PADDING_LEFT * scale;
    const paddingRight = CHART_PADDING_RIGHT * scale;
    const usableWidth = rect.width - paddingLeft - paddingRight;
    const offsets = getSeriesDayOffsets();
    const maxOffset = offsets.length > 0 ? offsets[offsets.length - 1] : 0;
    const pointerX = event.clientX - rect.left;

    const positions = offsets.map((offset) => {
      if (maxOffset <= 0) {
        return paddingLeft + usableWidth / 2;
      }
      return paddingLeft + (offset / maxOffset) * usableWidth;
    });

    let nextIndex = 0;
    let minDistance = Number.POSITIVE_INFINITY;
    positions.forEach((position, index) => {
      const distance = Math.abs(pointerX - position);
      if (distance < minDistance) {
        minDistance = distance;
        nextIndex = index;
      }
    });

    hoverIndex = nextIndex;
  }

  function clearHover() {
    hoverIndex = null;
  }

  const range = $derived(getSeriesRange());
  const trendLine = $derived(calculateTrendLine(range));
  const dailyTrend = $derived(calculateDailyTrend());
  const hoverItem = $derived(hoverIndex !== null ? series[hoverIndex] : null);
  const hoverPoint = $derived(hoverIndex !== null ? getPoint(hoverIndex, range) : null);
</script>

<div class="card rounded-xl p-4">
  <div class="flex items-center justify-between mb-3">
    <div class="flex items-center gap-2">
      <span class={`legend-dot ${legendClass}`}></span>
      <span class="text-sm font-medium">{title}</span>
    </div>
    <span class="text-xs text-muted">{formatTrend(dailyTrend)}</span>
  </div>

  <div
    class="chart-wrap-small"
    role="img"
    aria-label={`${title} 추이 차트`}
    onmousemove={handleChartMove}
    onmouseleave={clearHover}
  >
    <svg viewBox={`0 0 ${CHART_WIDTH} ${CHART_HEIGHT}`} class="w-full">
      <rect x="0" y="0" width={CHART_WIDTH} height={CHART_HEIGHT} fill="transparent" />
      <line x1={CHART_PADDING_LEFT} y1={CHART_PADDING_Y} x2={CHART_PADDING_LEFT} y2={CHART_HEIGHT - CHART_PADDING_Y} stroke="#e2e8f0" stroke-width="1" />
      <line x1={CHART_PADDING_LEFT} y1={CHART_HEIGHT - CHART_PADDING_Y} x2={CHART_WIDTH - CHART_PADDING_RIGHT} y2={CHART_HEIGHT - CHART_PADDING_Y} stroke="#e2e8f0" stroke-width="1" />

      {#each getYLabels(range) as label}
        <text x={CHART_PADDING_LEFT - 4} y={label.y + 3} text-anchor="end" font-size="9" fill="#9ca3af">
          {formatAxisValue(label.value)}
        </text>
        <line x1={CHART_PADDING_LEFT - 2} y1={label.y} x2={CHART_PADDING_LEFT} y2={label.y} stroke="#e2e8f0" stroke-width="1" />
      {/each}

      {#if trendLine}
        <polyline points={trendLine} fill="none" stroke={strokeColor} stroke-width="1.5" stroke-dasharray="4,3" opacity="0.5" />
      {/if}

      {#each buildSegments(range) as segment}
        <polyline points={segment} fill="none" stroke={strokeColor} stroke-width="2" />
      {/each}

      {#if hoverPoint}
        <circle cx={hoverPoint.x} cy={hoverPoint.y} r="3" fill={strokeColor} />
      {/if}
    </svg>

    {#if hoverItem && hoverPoint}
      <div class="chart-tooltip-small">
        <div class="text-xs text-muted">{formatDateShort(hoverItem.measuredDate)}</div>
        <div class="font-medium">{hoverPoint.value} {unit}</div>
      </div>
    {/if}
  </div>

  <div class="flex justify-between text-xs text-muted mt-2 px-2">
    <span>{series[0] ? formatDateShort(series[0].measuredDate) : ''}</span>
    <span>{series[series.length - 1] ? formatDateShort(series[series.length - 1].measuredDate) : ''}</span>
  </div>
</div>
