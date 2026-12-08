  // The app lock (lock.rs) locks once MessDesk has gone unused for the time
  // set in Settings; typing, clicking, scrolling or moving the pointer here is
  // use. Told at most every 10 s. Call windows can't call MessDesk, and lock.rs
  // counts them in use while focused.
  if (!window.opener) {
    let lastReport = 0;
    const used = () => {
      const now = performance.now();
      if (now - lastReport < 10000) return;
      lastReport = now;
      invoke('report_activity').catch(() => {});
    };
    for (const type of ['keydown', 'pointerdown', 'pointermove', 'wheel']) {
      window.addEventListener(type, used, { capture: true, passive: true });
    }
  }
