<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { dbWatcher } from '$lib/stores/dbWatcher.svelte';
  import BodyMetricChart from '$lib/components/BodyMetricChart.svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { getLocalDateString } from '$lib/utils/date';

  interface DashboardData {
    date: string;
    dailyNote: string | null;
    exerciseNoteTitle: string | null;
    exerciseNote: string | null;
    weight: {
      weight: number;
      skeletalMuscleMass: number | null;
      bodyFatPercentage: number | null;
    } | null;
    meals: {
      totalCalories: number;
      totalProtein: number;
      totalCarbs: number;
      totalFat: number;
    };
    exercises: {
      totalDuration: number;
    };
  }

  interface WeekDayData {
    date: string;
    dailyNote: string | null;
    exerciseNoteTitle: string | null;
    exerciseNote: string | null;
    weight: number | null;
    meals: {
      items: string[];
      totalCalories: number;
      byType: Record<string, string[]>;
    };
    exercises: {
      items: string[];
      totalDuration: number;
    };
  }

  interface WeekData {
    startDate: string;
    endDate: string;
    days: number;
    dailyData: WeekDayData[];
  }

  interface WeightSeriesItem {
    measuredDate: string;
    weight: number;
    skeletalMuscleMass: number | null;
    bodyFatPercentage: number | null;
  }

  let dashboardData = $state<DashboardData | null>(null);
  let weekData = $state<WeekData | null>(null);
  let weightSeries = $state<WeightSeriesItem[]>([]);
  let weightRangeFilter = $state<'all' | '30d' | '7d'>('30d');
  let loading = $state(true);
  let hoveredMealDay = $state<{ day: WeekDayData; rect: DOMRect } | null>(null);
  let hoveredExerciseDay = $state<{ day: WeekDayData; rect: DOMRect } | null>(null);
  let error = $state<string | null>(null);

  // 새벽 4시 기점으로 오늘 날짜 계산
  function getEffectiveToday(): Date {
    const now = new Date();
    const hour = now.getHours();

    // 0시~4시 사이면 전날로 처리
    if (hour < 4) {
      const yesterday = new Date(now);
      yesterday.setDate(yesterday.getDate() - 1);
      return yesterday;
    }

    return now;
  }

  async function fetchDashboard() {
    try {
      loading = true;
      const effectiveToday = getEffectiveToday();
      const todayStr = getLocalDateString(effectiveToday);

      const [todayData, weeklyData] = await Promise.all([
        invoke<DashboardData>('get_dashboard', { targetDate: todayStr }),
        invoke<WeekData>('get_weekly_dashboard', { days: 7 })
      ]);

      dashboardData = todayData;
      weekData = weeklyData;
      error = null;
    } catch (err) {
      error = err instanceof Error ? err.message : 'Unknown error';
      console.error('Dashboard fetch error:', err);
    } finally {
      loading = false;
    }
  }

  function getWeightRangeDays(range: 'all' | '30d' | '7d'): number | null {
    if (range === '7d') return 7;
    if (range === '30d') return 30;
    return null;
  }

  async function fetchWeightSeries() {
    try {
      const days = getWeightRangeDays(weightRangeFilter);
      const payload = days ? { days } : { days: 36500 };
      const data = await invoke<WeightSeriesItem[]>('get_weights', payload);
      weightSeries = [...data].reverse();
    } catch (err) {
      console.error('Weight series fetch error:', err);
    }
  }

  // 요일 변환
  function getWeekday(dateStr: string): string {
    const date = new Date(dateStr);
    const weekdays = ['일', '월', '화', '수', '목', '금', '토'];
    return weekdays[date.getDay()];
  }

  // 날짜와 요일을 한 줄로 포맷
  function formatDateWithWeekday(dateStr: string): string {
    const date = new Date(dateStr);
    const formatted = `${date.getMonth() + 1}/${date.getDate()}`;
    const weekday = getWeekday(dateStr);
    return `${formatted} (${weekday})`;
  }

  // meal_type을 한글로 변환
  const mealTypeLabels: Record<string, string> = {
    breakfast: '아침',
    lunch: '점심',
    dinner: '저녁',
    snack: '간식',
    supplement: '보충제'
  };

  // 식사 타입 순서 고정 (아침 → 점심 → 저녁 → 간식 → 보충제)
  const mealTypeOrder = ['breakfast', 'lunch', 'dinner', 'snack', 'supplement'];

  let unsubscribe: (() => void) | null = null;

  onMount(() => {
    fetchDashboard();

    // DB 변경 감지 시작
    dbWatcher.startWatching();

    // DB 변경 감지 시 자동 새로고침
    unsubscribe = dbWatcher.onChange(() => {
      fetchDashboard();
      fetchWeightSeries();
    });
  });

  onDestroy(() => {
    if (unsubscribe) {
      unsubscribe();
    }
    dbWatcher.stopWatching();
  });

  $effect(() => {
    weightRangeFilter;
    fetchWeightSeries();
  });

  function handleMealCardEnter(event: MouseEvent, day: WeekDayData) {
    const target = event.currentTarget as HTMLElement;
    const rect = target.getBoundingClientRect();
    hoveredMealDay = { day, rect };
  }

  function handleMealCardLeave() {
    hoveredMealDay = null;
  }

  function handleExerciseCardEnter(event: MouseEvent, day: WeekDayData) {
    const target = event.currentTarget as HTMLElement;
    const rect = target.getBoundingClientRect();
    hoveredExerciseDay = { day, rect };
  }

  function handleExerciseCardLeave() {
    hoveredExerciseDay = null;
  }
</script>

<div class="max-w-7xl mx-auto">

  {#if loading}
    <div class="text-center py-12">
      <p class="text-muted">데이터 로딩 중...</p>
    </div>
  {:else if error}
    <div class="rounded-lg p-6 shadow-md bg-error text-white">
      <p>오류: {error}</p>
    </div>
  {:else if dashboardData}
    <!-- Summary Cards -->
    <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6 mb-8">
      <div class="card rounded-xl p-6">
        <div class="text-3xl mb-2">⚖️</div>
        <h3 class="text-label">현재 체중</h3>
        <p class="text-2xl font-bold mt-2 text-accent">
          {dashboardData.weight?.weight ?? '--'} kg
        </p>
      </div>

      <div class="card rounded-xl p-6">
        <div class="text-3xl mb-2">💪</div>
        <h3 class="text-label">골격근량</h3>
        <p class="text-2xl font-bold mt-2 text-accent">
          {dashboardData.weight?.skeletalMuscleMass ?? '--'} kg
        </p>
      </div>

      <div class="card rounded-xl p-6">
        <div class="text-3xl mb-2">📉</div>
        <h3 class="text-label">체지방률</h3>
        <p class="text-2xl font-bold mt-2 text-accent">
          {dashboardData.weight?.bodyFatPercentage ?? '--'} %
        </p>
      </div>

      <div class="card rounded-xl p-6">
        <div class="text-3xl mb-2">🍽️</div>
        <h3 class="text-label">오늘 섭취 칼로리</h3>
        <p class="text-2xl font-bold mt-2 text-accent">
          {dashboardData.meals.totalCalories} kcal
        </p>
      </div>
    </div>

    {#if dashboardData.dailyNote}
      <div class="card rounded-xl p-5 mb-8" style="background: var(--color-primary-50); border: 1px solid var(--color-primary-100);">
        <div class="text-sm font-semibold text-accent">오늘의 메모</div>
        <div class="text-lg font-semibold text-primary mt-2">{dashboardData.dailyNote}</div>
      </div>
    {/if}

    <!-- Weekly Meals -->
    {#if weekData}
      <div class="mb-8 relative">
        <h2 class="section-title">🍽️ 주간 식단 (최근 7일)</h2>
        <div class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-4 lg:grid-cols-7 gap-3">
          {#each weekData.dailyData as day}
            <div
              class="card rounded-xl p-4 flex flex-col min-h-[180px] cursor-pointer transition-shadow hover:shadow-lg"
              role="presentation"
              onmouseenter={(e) => handleMealCardEnter(e, day)}
              onmouseleave={handleMealCardLeave}
            >
              <div class="text-center mb-3 pb-2 border-b border-default">
                <div class="text-xs font-semibold text-secondary">
                  {formatDateWithWeekday(day.date)}
                </div>
                {#if day.dailyNote}
                  <div class="text-[11px] text-accent mt-2 truncate">
                    {day.dailyNote}
                  </div>
                {/if}
              </div>

              <div class="flex flex-col flex-grow">
                {#if day.meals.items.length > 0}
                  <div class="space-y-2 flex-grow">
                    {#each mealTypeOrder as mealType}
                      {#if day.meals.byType[mealType] && day.meals.byType[mealType].length > 0}
                        <div class="space-y-1">
                          <div class="text-xs font-semibold text-accent">
                            {mealTypeLabels[mealType] || mealType}
                          </div>
                          {#each day.meals.byType[mealType] as meal}
                            <div class="text-xs truncate pl-2 text-secondary">
                              • {meal}
                            </div>
                          {/each}
                        </div>
                      {/if}
                    {/each}
                  </div>
                  <div class="text-sm font-bold mt-auto pt-3 text-center text-accent border-t border-default">
                    {day.meals.totalCalories} kcal
                  </div>
                {:else}
                  <div class="text-xs text-center text-muted flex-grow flex items-center justify-center">기록 없음</div>
                {/if}
              </div>
            </div>
          {/each}
        </div>

        <!-- Hover Popup -->
        {#if hoveredMealDay && hoveredMealDay.day.meals.items.length > 0}
          {@const popupWidth = 320}
          {@const showOnLeft = hoveredMealDay.rect.left + hoveredMealDay.rect.width + popupWidth + 20 > window.innerWidth}
          {@const popupLeft = showOnLeft
            ? hoveredMealDay.rect.left - popupWidth - 8
            : hoveredMealDay.rect.left + hoveredMealDay.rect.width + 8}
          {@const popupTop = Math.max(10, Math.min(hoveredMealDay.rect.top - 20, window.innerHeight - 400))}
          <div
            class="fixed z-50 bg-surface rounded-xl shadow-2xl p-5 border border-default pointer-events-none"
            style="top: {popupTop}px; left: {popupLeft}px; width: {popupWidth}px;"
          >
            <div class="text-center mb-4 pb-3 border-b border-default">
              <div class="text-sm font-bold text-primary">
                {formatDateWithWeekday(hoveredMealDay.day.date)}
              </div>
              {#if hoveredMealDay.day.dailyNote}
                <div class="text-xs text-accent mt-2">
                  {hoveredMealDay.day.dailyNote}
                </div>
              {/if}
            </div>

            <div class="space-y-3">
              {#each mealTypeOrder as mealType}
                {#if hoveredMealDay.day.meals.byType[mealType] && hoveredMealDay.day.meals.byType[mealType].length > 0}
                  <div class="space-y-1">
                    <div class="text-sm font-semibold text-accent">
                      {mealTypeLabels[mealType] || mealType}
                    </div>
                    {#each hoveredMealDay.day.meals.byType[mealType] as meal}
                      <div class="text-sm pl-3 text-secondary">
                        • {meal}
                      </div>
                    {/each}
                  </div>
                {/if}
              {/each}
            </div>

            <div class="text-base font-bold mt-4 pt-3 text-center text-accent border-t border-default">
              총 {hoveredMealDay.day.meals.totalCalories} kcal
            </div>
          </div>
        {/if}
      </div>

      <!-- Weekly Exercises -->
      <div class="mb-8 relative">
        <h2 class="section-title">💪 주간 운동 (최근 7일)</h2>
        <div class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-4 lg:grid-cols-7 gap-3">
          {#each weekData.dailyData as day}
            <div
              class="card rounded-xl p-4 flex flex-col min-h-[140px] cursor-pointer transition-shadow hover:shadow-lg"
              role="presentation"
              onmouseenter={(e) => handleExerciseCardEnter(e, day)}
              onmouseleave={handleExerciseCardLeave}
            >
              <div class="text-center mb-3 pb-2 border-b border-default">
                <div class="text-xs font-semibold text-secondary">
                  {formatDateWithWeekday(day.date)}
                </div>
                {#if day.exerciseNote}
                  <div class="text-[11px] text-accent mt-2 truncate">
                    {day.exerciseNoteTitle ?? '메모'}
                  </div>
                {/if}
              </div>

              <div class="flex flex-col flex-grow">
                {#if day.exercises.items.length > 0}
                  <div class="space-y-1 flex-grow">
                    {#each day.exercises.items as exercise}
                      <div class="text-xs truncate text-secondary">
                        • {exercise}
                      </div>
                    {/each}
                  </div>
                  <div class="text-sm font-bold mt-auto pt-2 text-center text-accent border-t border-default">
                    {day.exercises.totalDuration}분
                  </div>
                {:else}
                  <div class="text-xs text-center text-muted flex-grow flex items-center justify-center">기록 없음</div>
                {/if}
              </div>
            </div>
          {/each}
        </div>

        <!-- Hover Popup -->
        {#if hoveredExerciseDay && (hoveredExerciseDay.day.exercises.items.length > 0 || hoveredExerciseDay.day.exerciseNote)}
          {@const popupWidth = 320}
          {@const showOnLeft = hoveredExerciseDay.rect.left + hoveredExerciseDay.rect.width + popupWidth + 20 > window.innerWidth}
          {@const popupLeft = showOnLeft
            ? hoveredExerciseDay.rect.left - popupWidth - 8
            : hoveredExerciseDay.rect.left + hoveredExerciseDay.rect.width + 8}
          {@const popupTop = Math.max(10, Math.min(hoveredExerciseDay.rect.top - 20, window.innerHeight - 360))}
          <div
            class="fixed z-50 bg-surface rounded-xl shadow-2xl p-5 border border-default pointer-events-none"
            style="top: {popupTop}px; left: {popupLeft}px; width: {popupWidth}px;"
          >
            <div class="text-center mb-4 pb-3 border-b border-default">
              <div class="text-sm font-bold text-primary">
                {formatDateWithWeekday(hoveredExerciseDay.day.date)}
              </div>
              {#if hoveredExerciseDay.day.exerciseNote}
                {#if hoveredExerciseDay.day.exerciseNoteTitle}
                  <div class="text-xs font-semibold text-accent mt-2">
                    {hoveredExerciseDay.day.exerciseNoteTitle}
                  </div>
                {/if}
                <div class="text-xs text-accent mt-2">
                  {hoveredExerciseDay.day.exerciseNote}
                </div>
              {/if}
            </div>

            {#if hoveredExerciseDay.day.exercises.items.length > 0}
              <div class="space-y-2">
                {#each hoveredExerciseDay.day.exercises.items as exercise}
                  <div class="text-sm text-secondary">
                    • {exercise}
                  </div>
                {/each}
              </div>
            {:else}
              <div class="text-sm text-muted text-center py-2">운동 기록 없음</div>
            {/if}

            <div class="text-base font-bold mt-4 pt-3 text-center text-accent border-t border-default">
              총 {hoveredExerciseDay.day.exercises.totalDuration}분
            </div>
          </div>
        {/if}
      </div>

      <!-- Body Metrics Chart -->
      <div class="mb-12">
        <div class="flex flex-wrap items-center justify-between gap-3 mb-4">
          <h2 class="section-title mb-0">📈 체성분 추이</h2>
          <div class="flex items-center gap-2">
            <button
              class="btn-filter"
              class:is-active={weightRangeFilter === 'all'}
              onclick={() => (weightRangeFilter = 'all')}
            >
              전체
            </button>
            <button
              class="btn-filter"
              class:is-active={weightRangeFilter === '30d'}
              onclick={() => (weightRangeFilter = '30d')}
            >
              최근 1개월
            </button>
            <button
              class="btn-filter"
              class:is-active={weightRangeFilter === '7d'}
              onclick={() => (weightRangeFilter = '7d')}
            >
              최근 7일
            </button>
          </div>
        </div>

        {#if weightSeries.length === 0}
          <div class="card rounded-xl p-6 text-center text-muted py-12">기록 없음</div>
        {:else}
          <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
            <BodyMetricChart
              series={weightSeries}
              title="체중 (kg)"
              unit="kg"
              metric="weight"
              strokeColor="#3b82f6"
              legendClass="legend-weight"
            />

            <BodyMetricChart
              series={weightSeries}
              title="골격근량 (kg)"
              unit="kg"
              metric="skeletalMuscleMass"
              strokeColor="#22c55e"
              legendClass="legend-muscle"
            />

            <BodyMetricChart
              series={weightSeries}
              title="체지방률 (%)"
              unit="%"
              metric="bodyFatPercentage"
              strokeColor="#f97316"
              legendClass="legend-fat"
            />
          </div>
        {/if}
      </div>
    {/if}
  {/if}
</div>
