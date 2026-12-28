<script lang="ts">
  import { scheduleChart, cancelChart } from '../services/telemetryNetwork';
  import { onMount, onDestroy } from 'svelte';
  import {
    Chart,
    LineController,
    LineElement,
    PointElement,
    LinearScale,
    CategoryScale,
    Tooltip,
    Filler,
    Legend,
    type ChartConfiguration,
    type ChartDataset
  } from 'chart.js';

  Chart.register(
    LineController,
    LineElement,
    PointElement,
    LinearScale,
    CategoryScale,
    Tooltip,
    Filler,
    Legend
  );

  export let title: string = 'Graph';
  export let labels: (string | number)[] = [];
  export let values: (number | null)[] = [];
  export let color: string = '#2f855a';
  export let unit: string = '';
  export let formal: boolean = false;
  export let series: { label: string; values: (number | null)[]; color: string }[] = [];

  let canvas: HTMLCanvasElement;
  let chart: Chart<'line'> | null = null;

  $: datasets = buildDatasets(series, title, values, color, formal);

  function buildDatasets(
    lines: typeof series, title: string, values: (number | null)[], color: string, formal: boolean
  ): ChartDataset<'line'>[] {
    return (lines.length ? lines : [{ label: title, values, color }]).map((line) => ({
      label: line.label,
      data: line.values,
      borderColor: line.color,
      backgroundColor: `${line.color}22`,
      borderWidth: formal ? 2.5 : 3.5,
      pointRadius: 0,
      pointHoverRadius: 5,
      tension: formal ? 0.08 : 0.2,
      spanGaps: false,
      fill: lines.length === 0 && !formal
    }));
  }

  function buildConfig(): ChartConfiguration<'line'> {
    return {
      type: 'line',
      data: {
        labels,
        datasets
      },
      options: {
        responsive: true,
        maintainAspectRatio: false,
        devicePixelRatio: Math.min(2, window.devicePixelRatio || 1),
        animation: false,
        interaction: {
          intersect: false,
          mode: 'index'
        },
        plugins: {
          legend: {
            display: series.length > 1
          },
          tooltip: {
            backgroundColor: '#ffffff',
            titleColor: '#101820',
            bodyColor: '#101820',
            borderColor: '#101820',
            borderWidth: 2,
            displayColors: series.length > 1,
            callbacks: {
              label: (context) => `${context.dataset.label}: ${context.parsed.y}${unit}`
            }
          }
        },
        scales: {
          x: {
            grid: {
              color: 'rgba(16, 24, 32, 0.18)'
            },
            ticks: {
              color: '#101820',
              maxTicksLimit: 5,
              font: {
                size: 11,
                weight: 'bold'
              }
            },
            border: {
              color: '#101820',
              width: 2
            }
          },
          y: {
            grid: {
              color: 'rgba(16, 24, 32, 0.18)'
            },
            ticks: {
              color: '#101820',
              maxTicksLimit: 5,
              font: {
                size: 11,
                weight: 'bold'
              }
            },
            border: {
              color: '#101820',
              width: 2
            }
          }
        }
      }
    };
  }

  onMount(() => {
    chart = new Chart(canvas, buildConfig());
  });

  function draw() {
    const target = chart;
    if (!target) return;
    target.data.labels = labels;
    // Keep Chart.js controllers when only the samples change.
    const previous = target.data.datasets;
    if (previous.length !== datasets.length) target.data.datasets = datasets;
    else datasets.forEach((dataset, index) => Object.assign(previous[index], dataset));
    target.update('none');
  }

  $: if (chart && labels && datasets) scheduleChart(draw);
  $: latest = values[values.length - 1];
  $: lastValue = typeof latest === 'number' && Number.isFinite(latest) ? latest.toFixed(2) + unit : '--';

  onDestroy(() => {
    cancelChart(draw);
    if (chart) {
      chart.destroy();
      chart = null;
    }
  });
</script>

<article class="chart-card" class:chart-card-formal={formal}>
  <div class="chart-header">
    <div class="chart-title">{title}</div>
    {#if series.length === 0}<div class="chart-value">{lastValue}</div>{/if}
  </div>

  <div class="chart-canvas-wrap">
    <canvas bind:this={canvas}></canvas>
  </div>
</article>
