  // Keyboard shortcuts in the spirit of the old desktop app (it showed
  // "Search (⌘K)"). Selectors avoid aria-labels, which Facebook translates.
  const isMac = /Mac/.test(navigator.platform);
  const isVisible = (el) => el && el.getBoundingClientRect().width > 0;
  const chatLinks = () =>
    [...document.querySelectorAll('[role="grid"] [role="row"] a[href*="/messages/"]')].filter(isVisible);
  const shortcuts = {
    search() {
      const inputs = [...document.querySelectorAll('input[type="search"]')];
      // A theme may fold the chat list's field away until it is used (see the
      // search box below).
      const input = inputs.find(isVisible) ?? inputs.find((el) => el.closest('[role="navigation"]'));
      input?.focus();
      input?.select();
    },
    newMessage() {
      document.querySelector('a[href="/messages/new/"]')?.click();
    },
    openChat(index) {
      chatLinks()[index]?.click();
    },
    moveChat(step) {
      const links = chatLinks();
      const current = links.findIndex((link) => new URL(link.href).pathname === location.pathname);
      links[Math.max(0, Math.min(links.length - 1, current + step))]?.click();
    },
  };
  // Also called from MessDesk's menu bar on macOS.
  window.__messdeskShortcut = (name, arg) => onChatsPage() && shortcuts[name]?.(arg);
  // The menu bar's shortcuts (menu.rs), by key, with Ctrl.
  const MENU_KEYS = {
    Comma: 'settings',
    Equal: 'zoom-in',
    NumpadAdd: 'zoom-in',
    Minus: 'zoom-out',
    NumpadSubtract: 'zoom-out',
    Digit0: 'zoom-reset',
    Numpad0: 'zoom-reset',
    KeyR: 'reload',
    KeyL: 'lock',
    BracketLeft: 'back',
    BracketRight: 'forward',
  };
  // With Ctrl+Shift (Ctrl+Shift+= is Ctrl++ on most keyboards).
  const MENU_SHIFT_KEYS = { KeyH: 'messages', Equal: 'zoom-in' };
  // Escape cancels a voice clip being recorded or replayed, like its X button
  // (marked by 09-marks). Pictures and dialogs keep Escape for themselves.
  window.addEventListener(
    'keydown',
    (event) => {
      if (event.key !== 'Escape' || !event.isTrusted || event.isComposing || event.defaultPrevented) return;
      if (isViewerOpen() || document.querySelector('[role="dialog"], [role="menu"]')) return;
      const cancel = [...document.querySelectorAll('[data-messdesk-ui="record-cancel"]')].find(isVisible);
      if (!cancel) return;
      event.preventDefault();
      event.stopPropagation();
      cancel.click();
    },
    true,
  );
  // Ctrl+/ (⌘/) lists these shortcuts, in MessDesk's language, over the page;
  // Esc, the same keys again or a click outside closes the list. Kept in
  // step with README's table and the keys here.
  const CHEAT_SHEET = 'messdesk-shortcuts';
  const cheatSheetStyle = document.createElement('style');
  cheatSheetStyle.textContent = `
    #${CHEAT_SHEET} {
      position: fixed;
      inset: 0;
      z-index: 2147483000;
      display: flex;
      align-items: center;
      justify-content: center;
      background: rgba(0, 0, 0, 0.4);
      font: 14px/20px system-ui, -apple-system, sans-serif;
    }
    #${CHEAT_SHEET} > div {
      min-width: 360px;
      max-height: 80vh;
      overflow: auto;
      padding: 16px 20px;
      border-radius: 8px;
      background: var(--card-background, #fff);
      box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3);
      color: var(--primary-text, #050505);
    }
    #${CHEAT_SHEET} h2 { margin: 0 0 12px; font-size: 17px; font-weight: 600; }
    #${CHEAT_SHEET} dl { display: grid; grid-template-columns: auto 1fr; gap: 8px 24px; margin: 0; }
    #${CHEAT_SHEET} dt { white-space: nowrap; }
    #${CHEAT_SHEET} dd { margin: 0; color: var(--secondary-text, #65676b); }
    #${CHEAT_SHEET} kbd {
      padding: 1px 6px;
      border: 1px solid var(--divider, #ced0d4);
      border-radius: 4px;
      background: var(--comment-background, #f0f2f5);
      font: inherit;
    }
  `;
  withRoot((root) => root.append(cheatSheetStyle));
  const toggleCheatSheet = () => {
    const open = document.getElementById(CHEAT_SHEET);
    if (open) return closeCheatSheet(open);
    const keys = (text) => (isMac ? text : text.replace(/[⌘⌃]/g, 'Ctrl+').replace(/⇧/g, 'Shift+'));
    const list = [
      ['⌘K', say('Search chats', 'Tìm kiếm đoạn chat')],
      ['⌘N', say('New message', 'Tin nhắn mới')],
      ['⌘1 … ⌘9', say('Open the 1st … 9th chat', 'Mở đoạn chat thứ 1 … 9')],
      ['⌘⇧] / ⌘⇧[', say('Next / previous chat', 'Đoạn chat sau / trước')],
      ['⌃Tab / ⌃⇧Tab', say('Next / previous chat', 'Đoạn chat sau / trước')],
      ['⌘⇧H', say('Back to the chat list', 'Về danh sách đoạn chat')],
      ['⌘[ / ⌘]', say('Back / forward', 'Quay lại / tiến tới')],
      ['⌘R', say('Reload', 'Tải lại')],
      ['⌘+ / ⌘− / ⌘0', say('Zoom in / out / actual size', 'Phóng to / thu nhỏ / kích thước thực')],
      ['⌘,', say('Settings', 'Cài đặt')],
      ['⌘L', say('Lock MessDesk', 'Khoá MessDesk')],
      ...(isMac ? [] : [['F11', say('Full screen', 'Toàn màn hình')]]),
      ['Esc', say('Cancel a voice clip', 'Huỷ đoạn ghi âm')],
      ['⌘/', say('These shortcuts', 'Danh sách phím tắt này')],
    ];
    const sheet = document.createElement('div');
    sheet.id = CHEAT_SHEET;
    sheet.setAttribute('role', 'dialog');
    sheet.setAttribute('aria-modal', 'true');
    const box = document.createElement('div');
    const title = document.createElement('h2');
    title.textContent = say('Keyboard shortcuts', 'Phím tắt');
    sheet.setAttribute('aria-label', title.textContent);
    const table = document.createElement('dl');
    for (const [combo, action] of list) {
      const dt = document.createElement('dt');
      keys(combo)
        .split(' ')
        .forEach((part, i) => {
          if (i) dt.append(' ');
          if (part === '/' || part === '…') dt.append(part);
          else dt.append(Object.assign(document.createElement('kbd'), { textContent: part }));
        });
      const dd = document.createElement('dd');
      dd.textContent = action;
      table.append(dt, dd);
    }
    box.append(title, table);
    sheet.append(box);
    sheet.addEventListener('click', (event) => event.target === sheet && closeCheatSheet(sheet));
    // Take the focus from the message box, so keys pressed while the sheet is
    // open don't type in (or Enter send) the draft behind it; give it back on close.
    cheatSheetReturnFocus = document.activeElement;
    sheet.tabIndex = -1;
    document.body.append(sheet);
    sheet.focus();
  };
  let cheatSheetReturnFocus = null;
  const closeCheatSheet = (sheet) => {
    sheet.remove();
    cheatSheetReturnFocus?.focus?.();
    cheatSheetReturnFocus = null;
  };
  window.addEventListener(
    'keydown',
    (event) => {
      const sheet = document.getElementById(CHEAT_SHEET);
      if (sheet && event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        closeCheatSheet(sheet);
        return;
      }
      if ((isMac ? event.metaKey : event.ctrlKey) && !event.altKey && (event.key === '/' || event.code === 'NumpadDivide')) {
        event.preventDefault();
        event.stopPropagation();
        toggleCheatSheet();
        return;
      }
      if (!isMac && !event.ctrlKey && !event.altKey && !event.metaKey && !event.shiftKey && event.code === 'F11') {
        event.preventDefault();
        event.stopPropagation();
        invoke('menu_shortcut', { id: 'toggle-fullscreen' }).catch(() => {});
        return;
      }
      const primary = isMac ? event.metaKey : event.ctrlKey;
      let action = null;
      if (primary && !event.shiftKey && !event.altKey && event.code === 'KeyK') action = ['search'];
      else if (primary && !event.shiftKey && !event.altKey && event.code === 'KeyN') action = ['newMessage'];
      else if (primary && !event.shiftKey && !event.altKey && /^Digit[1-9]$/.test(event.code))
        action = ['openChat', Number(event.code.slice(5)) - 1];
      else if (primary && event.shiftKey && event.code === 'BracketRight') action = ['moveChat', 1];
      else if (primary && event.shiftKey && event.code === 'BracketLeft') action = ['moveChat', -1];
      else if (event.ctrlKey && event.code === 'Tab') action = ['moveChat', event.shiftKey ? -1 : 1];
      if (!action && !isMac && event.ctrlKey && !event.altKey && !event.metaKey) {
        // Windows and Linux have no menu bar, so its shortcuts start here.
        const menu = event.shiftKey ? MENU_SHIFT_KEYS[event.code] : MENU_KEYS[event.code];
        if (menu) {
          event.preventDefault();
          event.stopPropagation();
          invoke('menu_shortcut', { id: menu }).catch(() => {});
          return;
        }
      }
      if (!action || !onChatsPage()) return;
      event.preventDefault();
      event.stopPropagation();
      shortcuts[action[0]](action[1]);
    },
    true,
  );

