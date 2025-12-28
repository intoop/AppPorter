import { colord, extend } from "colord";
import lchPlugin from "colord/plugins/lch";

extend([lchPlugin]);

interface ThemeColors {
    background: string;
    foreground: string;
    card: string;
    cardForeground: string;
    popover: string;
    popoverForeground: string;
    primary: string;
    primaryForeground: string;
    secondary: string;
    secondaryForeground: string;
    muted: string;
    mutedForeground: string;
    accent: string;
    accentForeground: string;
    destructive: string;
    border: string;
    input: string;
    ring: string;
    sidebar: string;
    sidebarForeground: string;
    sidebarPrimary: string;
    sidebarPrimaryForeground: string;
    sidebarAccent: string;
    sidebarAccentForeground: string;
    sidebarBorder: string;
    sidebarRing: string;
}

function generateThemeColors(accentColor: string): ThemeColors {
    const accent = colord(accentColor);

    if (isDark()) {
        return {
            background: "oklch(0.145 0 0)",
            foreground: "oklch(0.985 0 0)",
            card: "oklch(0.205 0 0)",
            cardForeground: "oklch(0.985 0 0)",
            popover: "oklch(0.205 0 0)",
            popoverForeground: "oklch(0.985 0 0)",
            primary: accent.lighten(0.2).toLchString(),
            primaryForeground: "oklch(0.205 0 0)",
            secondary: "oklch(0.269 0 0)",
            secondaryForeground: "oklch(0.985 0 0)",
            muted: "oklch(0.269 0 0)",
            mutedForeground: "oklch(0.708 0 0)",
            accent: accent.darken(0.5).desaturate(0.7).toLchString(),
            accentForeground: "oklch(0.985 0 0)",
            destructive: "oklch(0.704 0.191 22.216)",
            border: "oklch(1 0 0 / 10%)",
            input: "oklch(1 0 0 / 15%)",
            ring: accent.darken(0.1).toLchString(),
            sidebar: "oklch(0.205 0 0)",
            sidebarForeground: "oklch(0.985 0 0)",
            sidebarPrimary: accent.lighten(0.1).toLchString(),
            sidebarPrimaryForeground: "oklch(0.985 0 0)",
            sidebarAccent: "oklch(0.269 0 0)",
            sidebarAccentForeground: "oklch(0.985 0 0)",
            sidebarBorder: "oklch(1 0 0 / 10%)",
            sidebarRing: accent.darken(0.1).toLchString(),
        };
    } else {
        return {
            background: "oklch(1 0 0)",
            foreground: "oklch(0.145 0 0)",
            card: "oklch(1 0 0)",
            cardForeground: "oklch(0.145 0 0)",
            popover: "oklch(1 0 0)",
            popoverForeground: "oklch(0.145 0 0)",
            primary: accent.darken(0.1).toLchString(),
            primaryForeground: "oklch(0.985 0 0)",
            secondary: "oklch(0.97 0 0)",
            secondaryForeground: "oklch(0.205 0 0)",
            muted: "oklch(0.97 0 0)",
            mutedForeground: "oklch(0.556 0 0)",
            accent: accent.lighten(0.4).desaturate(0.7).toLchString(),
            accentForeground: "oklch(0.205 0 0)",
            destructive: "oklch(0.577 0.245 27.325)",
            border: "oklch(0.922 0 0)",
            input: "oklch(0.922 0 0)",
            ring: accent.lighten(0.2).toLchString(),
            sidebar: "oklch(0.985 0 0)",
            sidebarForeground: "oklch(0.145 0 0)",
            sidebarPrimary: accent.darken(0.1).toLchString(),
            sidebarPrimaryForeground: "oklch(0.985 0 0)",
            sidebarAccent: "oklch(0.97 0 0)",
            sidebarAccentForeground: "oklch(0.205 0 0)",
            sidebarBorder: "oklch(0.922 0 0)",
            sidebarRing: accent.lighten(0.2).toLchString(),
        };
    }
}

export function applyTheme(accentColor: string): void {
    const colors = generateThemeColors(accentColor);
    const root = document.documentElement;

    const colorMap = {
        "--background": colors.background,
        "--foreground": colors.foreground,
        "--card": colors.card,
        "--card-foreground": colors.cardForeground,
        "--popover": colors.popover,
        "--popover-foreground": colors.popoverForeground,
        "--primary": colors.primary,
        "--primary-foreground": colors.primaryForeground,
        "--secondary": colors.secondary,
        "--secondary-foreground": colors.secondaryForeground,
        "--muted": colors.muted,
        "--muted-foreground": colors.mutedForeground,
        "--accent": colors.accent,
        "--accent-foreground": colors.accentForeground,
        "--destructive": colors.destructive,
        "--border": colors.border,
        "--input": colors.input,
        "--ring": colors.ring,
        "--sidebar": colors.sidebar,
        "--sidebar-foreground": colors.sidebarForeground,
        "--sidebar-primary": colors.sidebarPrimary,
        "--sidebar-primary-foreground": colors.sidebarPrimaryForeground,
        "--sidebar-accent": colors.sidebarAccent,
        "--sidebar-accent-foreground": colors.sidebarAccentForeground,
        "--sidebar-border": colors.sidebarBorder,
        "--sidebar-ring": colors.sidebarRing,
    };

    Object.entries(colorMap).forEach(([property, value]) => {
        root.style.setProperty(property, value);
    });
}

function isDark(): boolean {
    return document.documentElement.classList.contains("dark");
}
