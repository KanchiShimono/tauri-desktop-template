import { CalendarIcon } from "lucide-react";
import { type ComponentProps, type RefCallback, useState } from "react";
import { ja } from "react-day-picker/locale/ja";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import { Calendar } from "@/components/ui/calendar";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";

type CalendarButtonProps = Readonly<
  Pick<ComponentProps<"button">, "id" | "disabled" | "aria-invalid" | "aria-describedby"> & {
    ref?: RefCallback<HTMLButtonElement>;
    onBlur: () => void;
    date?: Readonly<Date>;
    onSelect: (day: Readonly<Date>) => void;
  }
>;

export function CalendarButton({ date, onSelect, ...props }: CalendarButtonProps) {
  const { t, i18n } = useTranslation();
  const [open, setOpen] = useState(false);
  const locale = i18n.resolvedLanguage;
  const dateLabel = date?.toLocaleDateString(locale, { dateStyle: "medium" });
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger
        {...props}
        title={dateLabel}
        render={<Button type="button" variant="outline" className="justify-start" />}
      >
        <CalendarIcon data-icon="inline-start" aria-hidden="true" />
        <span className="truncate">{dateLabel ?? t("todoBoard.chooseDate")}</span>
      </PopoverTrigger>
      <PopoverContent align="start" className="w-auto p-0">
        <Calendar
          mode="single"
          required
          selected={date}
          defaultMonth={date}
          locale={locale === "ja" ? ja : undefined}
          onSelect={(day: Readonly<Date>) => {
            onSelect(day);
            setOpen(false);
          }}
        />
      </PopoverContent>
    </Popover>
  );
}
