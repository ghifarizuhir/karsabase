import type { IconName } from "./iconNames";

export interface TitleBarTab {
  id: string;
  title: string;
  emoji?: string | null;
  iconName?: IconName | null;
  iconColor?: string;
}
