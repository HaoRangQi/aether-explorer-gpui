const motionPreference = window.matchMedia("(prefers-reduced-motion: reduce)");
let reduceMotion = motionPreference.matches;

const translate = (key, variables) => {
  if (window.AetherI18n?.t) return window.AetherI18n.t(key, variables);
  if (key === "showcase.status") {
    return `第 ${variables.current} 组，共 ${variables.total} 组，${variables.title}`;
  }
  if (key === "showcase.pauseReduced") return "自动播放已关闭，已遵循减少动态效果设置";
  if (key === "showcase.resume") return "继续自动播放";
  if (key === "showcase.pause") return "暂停自动播放";
  return key;
};

const revealItems = [...document.querySelectorAll("[data-reveal]")];
if (!reduceMotion && "IntersectionObserver" in window) {
  document.documentElement.classList.add("has-reveal");
  const reveal = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        entry.target.dataset.in = "";
        reveal.unobserve(entry.target);
      }
    },
    { rootMargin: "0px 0px -7% 0px", threshold: 0.06 },
  );
  revealItems.forEach((item) => reveal.observe(item));
} else {
  revealItems.forEach((item) => (item.dataset.in = ""));
}

const showcase = document.querySelector("[data-showcase]");
if (showcase) {
  const slides = [...showcase.querySelectorAll("[data-showcase-slide]")];
  const tabs = [...showcase.querySelectorAll("[data-showcase-to]")];
  const captions = [...document.querySelectorAll("[data-showcase-caption]")];
  const track = showcase.querySelector("[data-showcase-track]");
  const viewport = showcase.querySelector("[data-showcase-viewport]");
  const progress = showcase.querySelector("[data-showcase-progress]");
  const current = showcase.querySelector("[data-showcase-current]");
  const title = showcase.querySelector("[data-showcase-title]");
  const status = showcase.querySelector("[data-showcase-status]");
  const pause = showcase.querySelector("[data-showcase-pause]");
  const previous = showcase.querySelector("[data-showcase-prev]");
  const next = showcase.querySelector("[data-showcase-next]");
  const autoplayMs = Math.max(3600, Number(showcase.dataset.autoplay) || 6200);

  if (slides.length > 1 && track && progress && pause) {
    let activeIndex = 0;
    let userPaused = false;
    let focusWithin = false;
    let pointerWithin = false;
    let pageVisible = !document.hidden;
    let elapsed = 0;
    let lastTimestamp = performance.now();
    let touchStart = null;

    const isAutoActive = () =>
      !reduceMotion && !userPaused && !focusWithin && !pointerWithin && pageVisible;

    const setProgress = (ratio) => {
      progress.style.transform = `scaleX(${Math.min(Math.max(ratio, 0), 1)})`;
    };

    const updatePauseUi = () => {
      const paused = reduceMotion || userPaused;
      pause.setAttribute("aria-pressed", String(paused));
      pause.setAttribute(
        "aria-label",
        reduceMotion
          ? translate("showcase.pauseReduced")
          : paused
            ? translate("showcase.resume")
            : translate("showcase.pause"),
      );
      pause.disabled = reduceMotion;
    };

    const goTo = (index, { manual = false } = {}) => {
      activeIndex = (index + slides.length) % slides.length;
      track.style.transform = `translateX(-${activeIndex * 100}%)`;

      slides.forEach((slide, slideIndex) => {
        const active = slideIndex === activeIndex;
        slide.classList.toggle("is-active", active);
        slide.toggleAttribute("inert", !active);
        if (active) {
          slide.removeAttribute("aria-hidden");
        } else {
          slide.setAttribute("aria-hidden", "true");
        }
      });

      tabs.forEach((tab, tabIndex) => {
        const active = tabIndex === activeIndex;
        tab.classList.toggle("is-active", active);
        if (active) {
          tab.setAttribute("aria-current", "true");
        } else {
          tab.removeAttribute("aria-current");
        }
      });

      captions.forEach((caption, captionIndex) => {
        const active = captionIndex === activeIndex;
        caption.classList.toggle("is-active", active);
        if (active) {
          caption.removeAttribute("aria-hidden");
        } else {
          caption.setAttribute("aria-hidden", "true");
        }
      });

      if (current) {
        current.textContent = String(activeIndex + 1).padStart(2, "0");
      }
      if (title) {
        title.textContent = slides[activeIndex].dataset.title || "";
      }
      if (manual && status) {
        status.textContent = translate("showcase.status", {
          current: activeIndex + 1,
          total: slides.length,
          title: slides[activeIndex].dataset.title || "",
        });
      }

      elapsed = 0;
      lastTimestamp = performance.now();
      setProgress(0);
    };

    const tick = (timestamp) => {
      const delta = Math.max(0, timestamp - lastTimestamp);
      lastTimestamp = timestamp;

      if (isAutoActive()) {
        elapsed += delta;
        const ratio = elapsed / autoplayMs;
        setProgress(ratio);
        if (ratio >= 1) {
          goTo(activeIndex + 1);
        }
      }

      window.requestAnimationFrame(tick);
    };

    tabs.forEach((tab) => {
      tab.addEventListener("click", () => {
        goTo(Number(tab.dataset.showcaseTo), { manual: true });
      });
    });

    previous?.addEventListener("click", () => {
      goTo(activeIndex - 1, { manual: true });
    });

    next?.addEventListener("click", () => {
      goTo(activeIndex + 1, { manual: true });
    });

    pause.addEventListener("click", () => {
      if (reduceMotion) return;
      userPaused = !userPaused;
      if (!userPaused) {
        focusWithin = false;
        lastTimestamp = performance.now();
      }
      updatePauseUi();
    });

    showcase.addEventListener("focusin", () => {
      focusWithin = true;
    });

    showcase.addEventListener("focusout", (event) => {
      if (!showcase.contains(event.relatedTarget)) {
        focusWithin = false;
      }
    });

    showcase.addEventListener("pointerenter", (event) => {
      pointerWithin = event.pointerType !== "touch";
    });

    showcase.addEventListener("pointerleave", () => {
      pointerWithin = false;
    });

    showcase.addEventListener("keydown", (event) => {
      if (event.key === "ArrowLeft") {
        event.preventDefault();
        goTo(activeIndex - 1, { manual: true });
      } else if (event.key === "ArrowRight") {
        event.preventDefault();
        goTo(activeIndex + 1, { manual: true });
      } else if (event.key === "Home") {
        event.preventDefault();
        goTo(0, { manual: true });
      } else if (event.key === "End") {
        event.preventDefault();
        goTo(slides.length - 1, { manual: true });
      }
    });

    viewport?.addEventListener(
      "touchstart",
      (event) => {
        const touch = event.changedTouches[0];
        touchStart = touch ? { x: touch.clientX, y: touch.clientY } : null;
      },
      { passive: true },
    );

    viewport?.addEventListener(
      "touchend",
      (event) => {
        const touch = event.changedTouches[0];
        if (!touchStart || !touch) return;
        const distance = touch.clientX - touchStart.x;
        const verticalDistance = touch.clientY - touchStart.y;
        touchStart = null;
        if (Math.abs(distance) < 42 || Math.abs(distance) <= Math.abs(verticalDistance)) return;
        goTo(activeIndex + (distance < 0 ? 1 : -1), { manual: true });
      },
      { passive: true },
    );

    viewport?.addEventListener("touchcancel", () => {
      touchStart = null;
    });

    document.addEventListener("visibilitychange", () => {
      pageVisible = !document.hidden;
      lastTimestamp = performance.now();
    });

    document.addEventListener("aether:localechange", () => {
      updatePauseUi();
      if (title) title.textContent = slides[activeIndex].dataset.title || "";
      if (status) {
        status.textContent = translate("showcase.status", {
          current: activeIndex + 1,
          total: slides.length,
          title: slides[activeIndex].dataset.title || "",
        });
      }
    });

    motionPreference.addEventListener?.("change", (event) => {
      reduceMotion = event.matches;
      updatePauseUi();
      lastTimestamp = performance.now();
      if (reduceMotion) {
        elapsed = 0;
        setProgress(0);
      }
    });

    updatePauseUi();
    goTo(0);
    window.requestAnimationFrame(tick);
  }
}

const links = [...document.querySelectorAll(".topbar nav a")];
const sections = links
  .map((link) => document.querySelector(link.getAttribute("href")))
  .filter(Boolean);

if ("IntersectionObserver" in window) {
  const current = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        for (const link of links) {
          if (link.getAttribute("href") === `#${entry.target.id}`) {
            link.setAttribute("aria-current", "true");
          } else {
            link.removeAttribute("aria-current");
          }
        }
      }
    },
    { rootMargin: "-30% 0px -60% 0px" },
  );
  sections.forEach((section) => current.observe(section));
}
