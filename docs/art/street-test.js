// Read only the two public CSV downloads for this page. The chart, summary
// and data links remain intact if a download fails or scripting is off.
(() => {
  const byId = id => document.getElementById(id);
  const panel = byId("run");
  if (!panel) return;
  const control = byId("run-time");
  const buttons = Array.from(panel.querySelectorAll("button"));
  const marker = byId("trace-position");
  const read = async (id, header) => {
    const response = await fetch(byId(id).href, { mode: "same-origin", credentials: "omit" });
    if (!response.ok) throw new Error("Report unavailable");
    const lines = (await response.text()).trim().split(/\r?\n/);
    if (lines.shift() !== header || !lines.length) throw new Error("Unexpected report");
    let last = -1;
    return lines.map(line => {
      // These columns are numbers and plain HUD prompts without commas.
      const cells = line.split(",");
      const time = Number(cells[0]);
      if (cells.length !== header.split(",").length || !Number.isFinite(time)
          || !Number.isFinite(Number(cells[1])) || time <= last || time > 240) {
        throw new Error("Invalid reading");
      }
      last = time;
      return { time, value: cells[1], milliseconds: cells[2], prompt: cells[3] };
    });
  };
  Promise.all([
    read("job-csv", "elapsed_seconds,shown_metres,goal_metres,hud_prompt"),
    read("frame-csv", "elapsed_seconds,host_fps,host_ms_per_frame")
  ]).then(([jobs, frames]) => {
    if (jobs[0].time !== 0 || Math.ceil(jobs[jobs.length - 1].time) !== Number(control.max)) return;
    const previous = (data, time) => {
      for (let i = data.length - 1; i >= 0; i--) {
        if (data[i].time <= time) return data[i];
      }
      return null;
    };
    const update = () => {
      const t = Math.min(Number(control.value), jobs[jobs.length - 1].time);
      const job = previous(jobs, t);
      const frame = previous(frames, t);
      const fps = frame ? frame.value + " host FPS · " + frame.milliseconds + " ms/frame" : "Waiting for FPS";
      const label = t.toFixed(1) + " s · " + job.value + " / 125 m · " + fps + " · " + job.prompt;
      byId("run-info").textContent = label;
      control.setAttribute("aria-valuetext", label);
      // Horizontal scale of street-test-work.svg, 0–240 seconds.
      marker.style.left = ((64 + 476 * t / 240) * 100 / 592) + "%";
      buttons.forEach(button => {
        button.setAttribute("aria-current", button.dataset.time === control.value ? "true" : "false");
      });
    };
    control.addEventListener("input", update);
    buttons.forEach(button => button.addEventListener("click", () => {
      control.value = button.dataset.time;
      update();
    }));
    update();
    marker.hidden = false;
    panel.hidden = false;
  }).catch(() => { /* The static figure and CSV links are always available. */ });
})();
