import { useId, useLayoutEffect, useRef, useState, type KeyboardEvent } from "react";

interface SettingsDropdownProps<T extends string | number> {
  label: string;
  options: { value: T; label: string }[];
  value: T;
  disabled?: boolean;
  onChange: (value: T) => void;
}

export function SettingsDropdown<T extends string | number>({
  label, options, value, disabled, onChange,
}: SettingsDropdownProps<T>) {
  const id = useId();
  const trigger = useRef<HTMLButtonElement>(null);
  const menu = useRef<HTMLUListElement>(null);
  const [activeIndex, setActiveIndex] = useState<number | null>(null);
  const open = activeIndex !== null && !disabled;
  const selectedIndex = Math.max(0, options.findIndex((option) => option.value === value));

  useLayoutEffect(() => {
    const button = trigger.current;
    const list = menu.current;
    if (!open || !button || !list) return;
    const anchor = button.getBoundingClientRect();
    const viewport = button.closest(".settings-page")?.getBoundingClientRect();
    const below = (viewport?.bottom ?? window.innerHeight) - anchor.bottom;
    const above = anchor.top - (viewport?.top ?? 0);
    const showAbove = below < list.scrollHeight + 8 && above > below;
    list.dataset.side = showAbove ? "above" : "below";
    list.style.maxHeight = `${Math.max(0, (showAbove ? above : below) - 8)}px`;
  }, [open]);

  useLayoutEffect(() => {
    if (!open || activeIndex === null) return;
    menu.current?.children[activeIndex]?.scrollIntoView({ block: "nearest" });
  }, [open, activeIndex]);

  const choose = (index: number) => {
    setActiveIndex(null);
    if (options[index].value !== value) onChange(options[index].value);
  };

  const handleKeyDown = (event: KeyboardEvent<HTMLButtonElement>) => {
    const current = activeIndex ?? selectedIndex;
    switch (event.key) {
      case "ArrowDown":
      case "ArrowUp": {
        event.preventDefault();
        const step = event.key === "ArrowDown" ? 1 : -1;
        setActiveIndex(open ? Math.max(0, Math.min(options.length - 1, current + step)) : selectedIndex);
        break;
      }
      case "Home":
      case "End":
        event.preventDefault();
        setActiveIndex(event.key === "Home" ? 0 : options.length - 1);
        break;
      case "Enter":
      case " ":
        event.preventDefault();
        if (open) choose(current);
        else setActiveIndex(selectedIndex);
        break;
      case "Escape":
        if (open) {
          event.preventDefault();
          event.stopPropagation();
          setActiveIndex(null);
        }
        break;
    }
  };

  return (
    <div className="setting-row">
      <span id={`${id}-label`}>{label}</span>
      <div className="settings-dropdown">
        <button
          ref={trigger}
          className="settings-dropdown-trigger"
          type="button"
          role="combobox"
          aria-labelledby={`${id}-label`}
          aria-controls={id}
          aria-expanded={open}
          aria-activedescendant={open ? `${id}-option-${activeIndex}` : undefined}
          disabled={disabled}
          onBlur={() => setActiveIndex(null)}
          onClick={(event) => {
            event.currentTarget.focus({ preventScroll: true });
            setActiveIndex(open ? null : selectedIndex);
          }}
          onKeyDown={handleKeyDown}
        >
          {options[selectedIndex].label}
          <span className="settings-dropdown-chevron" aria-hidden="true" />
        </button>
        <ul ref={menu} id={id} role="listbox" aria-labelledby={`${id}-label`}
          className="settings-dropdown-menu" hidden={!open}>
          {options.map((option, index) => (
            <li key={option.value} id={`${id}-option-${index}`} role="option"
              aria-selected={index === selectedIndex} data-active={index === activeIndex}
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => choose(index)}>
              {option.label}
            </li>
          ))}
        </ul>
      </div>
    </div>
  );
}
