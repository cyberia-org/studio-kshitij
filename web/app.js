import init, { StudioWasm } from "./pkg/studio_wasm.js";

function currentIstMinutes() {
  const now = new Date();
  const utcMinutes = now.getUTCHours() * 60 + now.getUTCMinutes();
  return (utcMinutes + 330) % 1440;
}

async function main() {
  await init();
  const studio = new StudioWasm();

  const statusPill = document.getElementById("ist-status");
  const istMins = currentIstMinutes();
  const open = studio.is_open_ist(istMins);
  statusPill.textContent = studio.status_label_ist(istMins);
  statusPill.classList.toggle("open", open);

  // Session Estimator
  const selService = document.getElementById("est-service");
  const rangeHours = document.getElementById("est-hours");
  const hoursVal = document.getElementById("est-hours-val");
  const chkEngineer = document.getElementById("est-engineer");
  const chkMastering = document.getElementById("est-mastering");
  const estTotal = document.getElementById("est-total");
  const estBreakdown = document.getElementById("est-breakdown");

  function updateEstimate() {
    const svc = Number(selService.value);
    const hrs = Number(rangeHours.value);
    const eng = chkEngineer.checked;
    const mast = chkMastering.checked;
    hoursVal.textContent = `${hrs} hr${hrs > 1 ? "s" : ""}`;
    const total = studio.estimate_total_inr(svc, hrs, eng, mast);
    estTotal.textContent = `₹${total.toLocaleString("en-IN")}`;
    estBreakdown.textContent = studio.estimate_summary(svc, hrs, eng, mast);
  }

  selService.addEventListener("change", updateEstimate);
  rangeHours.addEventListener("input", updateEstimate);
  chkEngineer.addEventListener("change", updateEstimate);
  chkMastering.addEventListener("change", updateEstimate);
  updateEstimate();

  // Live Rust/WASM Acoustic Visualizer
  const canvas = document.getElementById("studio-canvas");
  const ctx = canvas.getContext("2d");
  const presetBtns = Array.from(document.querySelectorAll(".preset-btn"));
  let activePreset = 0;

  presetBtns.forEach((btn) => {
    btn.addEventListener("click", () => {
      activePreset = Number(btn.dataset.preset || 0);
      presetBtns.forEach((b) => b.classList.toggle("active", b === btn));
    });
  });

  let viewW = 480;
  let viewH = 210;

  function resizeCanvas() {
    const rect = canvas.parentElement.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    viewW = Math.max(220, Math.floor(rect.width));
    viewH = Math.max(160, Math.floor(rect.height));
    canvas.width = Math.floor(viewW * dpr);
    canvas.height = Math.floor(viewH * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  }

  const ro = new ResizeObserver(resizeCanvas);
  ro.observe(canvas.parentElement);
  resizeCanvas();

  function render(nowMs) {
    const tSec = nowMs / 1000;
    const barCount = viewW < 360 ? 24 : 36;
    const bars = studio.spectrum_bars(tSec, activePreset, barCount);
    const wave = studio.waveform_points(tSec, activePreset, 72);

    ctx.clearRect(0, 0, viewW, viewH);

    // Subtle console grid
    ctx.strokeStyle = "rgba(255, 255, 255, 0.05)";
    ctx.lineWidth = 1;
    for (let y = 1; y < 4; y++) {
      const py = (viewH * y) / 4;
      ctx.beginPath();
      ctx.moveTo(0, py);
      ctx.lineTo(viewW, py);
      ctx.stroke();
    }

    // Spectrum bars
    const padX = 12;
    const usableW = viewW - padX * 2;
    const slotW = usableW / bars.length;
    const barW = Math.max(3, slotW * 0.62);
    const grad = ctx.createLinearGradient(0, viewH, 0, 16);
    grad.addColorStop(0, "rgba(245, 158, 11, 0.25)");
    grad.addColorStop(1, "rgba(251, 113, 133, 0.85)");
    ctx.fillStyle = grad;

    for (let i = 0; i < bars.length; i++) {
      const h = bars[i] * (viewH - 28);
      const x = padX + i * slotW + (slotW - barW) * 0.5;
      const y = viewH - 12 - h;
      ctx.fillRect(x, y, barW, h);
    }

    // Glowing waveform overlay
    ctx.beginPath();
    for (let i = 0; i < wave.length; i++) {
      const x = padX + (i / Math.max(1, wave.length - 1)) * usableW;
      const y = viewH * 0.45 + wave[i] * (viewH * 0.28);
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.strokeStyle = "#f59e0b";
    ctx.lineWidth = 2;
    ctx.stroke();

    requestAnimationFrame(render);
  }

  requestAnimationFrame(render);

  // Studio Photo Lightbox
  const lightbox = document.getElementById("photo-lightbox");
  const lightboxImg = document.getElementById("lightbox-img");
  const lightboxCaption = document.getElementById("lightbox-caption");
  const lightboxClose = document.getElementById("lightbox-close");

  document.querySelectorAll(".gallery-trigger").forEach((trigger) => {
    trigger.addEventListener("click", () => {
      if (!lightbox || !lightboxImg) return;
      lightboxImg.src = trigger.dataset.full || "";
      if (lightboxCaption) {
        lightboxCaption.textContent = trigger.dataset.caption || "";
      }
      if (typeof lightbox.showModal === "function") {
        lightbox.showModal();
      } else {
        lightbox.setAttribute("open", "");
      }
    });
  });

  function closeLightbox() {
    if (!lightbox) return;
    if (typeof lightbox.close === "function" && lightbox.open) {
      lightbox.close();
    } else {
      lightbox.removeAttribute("open");
    }
  }

  if (lightboxClose) {
    lightboxClose.addEventListener("click", closeLightbox);
  }
  if (lightbox) {
    lightbox.addEventListener("click", (ev) => {
      if (ev.target === lightbox) {
        closeLightbox();
      }
    });
  }
}

main();
