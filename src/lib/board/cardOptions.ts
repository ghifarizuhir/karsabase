import type { CardAlign, CardTextSize, CardVariant } from "./elements";

/** Labels + tooltips for the card floating style menu. */
export const CARD_VARIANTS: { id: CardVariant; label: string; title: string }[] = [
  { id: "filled", label: "Fill", title: "Filled card" },
  { id: "sticky", label: "Sticky", title: "Sticky note" },
  { id: "outline", label: "Line", title: "Outlined card" },
  { id: "text", label: "Text", title: "Plain text" },
];

export const CARD_SIZES: { id: CardTextSize; label: string; title: string }[] = [
  { id: "sm", label: "S", title: "Small text" },
  { id: "md", label: "M", title: "Medium text" },
  { id: "lg", label: "L", title: "Large text" },
];

export const CARD_ALIGNS: { id: CardAlign; title: string }[] = [
  { id: "left", title: "Align left" },
  { id: "center", title: "Align center" },
  { id: "right", title: "Align right" },
];
