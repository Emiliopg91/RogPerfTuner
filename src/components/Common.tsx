import { ReactNode } from "react";
import {
    Box,
    Button,
    Dialog,
    DialogActions,
    DialogContent,
    DialogContentText,
    DialogTitle,
    MenuItem,
    Paper,
    Select,
    Typography,
} from "@mui/material";

import { useTranslate } from "@/context/I18nContext";

/// Titled group of settings (QGroupBox + QFormLayout): rows share the label column, any other child spans
/// the whole width
export function Section({
    title,
    children,
}: {
    title: string;
    children: ReactNode;
}) {
    return (
        <Paper
            variant="outlined"
            sx={{
                px: 1.5,
                pt: 1,
                pb: 1.5,
                display: "grid",
                gridTemplateColumns: "max-content minmax(0, 1fr)",
                alignItems: "center",
                columnGap: 1,
                rowGap: 1,
                "& > :not(.form-label):not(.form-field)": {
                    gridColumn: "1 / -1",
                },
            }}
        >
            <Typography sx={{ textAlign: "center", mb: 0.5 }}>
                {title}
            </Typography>
            {children}
        </Paper>
    );
}

/// Label + control row (QFormLayout row)
export function Row({
    label,
    children,
}: {
    label: string;
    children: ReactNode;
}) {
    return (
        <>
            <Typography className="form-label" sx={{ textAlign: "right" }}>
                {label}:
            </Typography>
            <Box
                className="form-field"
                sx={{
                    display: "flex",
                    gap: 1,
                    alignItems: "center",
                    minWidth: 0,
                }}
            >
                {children}
            </Box>
        </>
    );
}

export interface Option<T extends string | number> {
    value: T;
    label: string;
}

/// Dropdown bound to a list of options
export function OptionSelect<T extends string | number>({
    value,
    options,
    disabled,
    onChange,
}: {
    value: T;
    options: Option<T>[];
    disabled?: boolean;
    onChange: (value: T) => void;
}) {
    return (
        <Select
            value={options.some((o) => o.value === value) ? value : ""}
            disabled={disabled}
            onChange={(e) => {
                const raw = e.target.value as T;
                const opt = options.find(
                    (o) => String(o.value) === String(raw),
                );
                if (opt) {
                    onChange(opt.value);
                }
            }}
        >
            {options.map((o) => (
                <MenuItem key={String(o.value)} value={o.value}>
                    {o.label}
                </MenuItem>
            ))}
        </Select>
    );
}

/// Content of a secondary window: scrollable body with the actions always visible at the bottom
export function WindowLayout({
    actions,
    children,
}: {
    actions: ReactNode;
    children: ReactNode;
}) {
    return (
        <Box sx={{ display: "flex", flexDirection: "column", height: "100vh" }}>
            <Box
                sx={{
                    flex: 1,
                    minHeight: 0,
                    overflowY: "auto",
                    display: "flex",
                    flexDirection: "column",
                    gap: 2,
                    p: 2,
                    // Children keep their height, the body scrolls instead
                    "& > *": { flexShrink: 0 },
                }}
            >
                {children}
            </Box>
            <Box
                sx={{
                    display: "flex",
                    flexWrap: "wrap",
                    gap: 1,
                    px: 2,
                    py: 1,
                    borderTop: 1,
                    borderColor: "divider",
                }}
            >
                {actions}
            </Box>
        </Box>
    );
}

/// Yes/no confirmation (YesNoDialog)
export function ConfirmDialog({
    open,
    title,
    body,
    onAnswer,
}: {
    open: boolean;
    title: string;
    body: string;
    onAnswer: (accepted: boolean) => void;
}) {
    const t = useTranslate();
    return (
        <Dialog open={open} onClose={() => onAnswer(false)}>
            <DialogTitle>{title}</DialogTitle>
            <DialogContent>
                <DialogContentText>{body}</DialogContentText>
            </DialogContent>
            <DialogActions>
                <Button onClick={() => onAnswer(false)}>{t("cancel")}</Button>
                <Button
                    variant="contained"
                    onClick={() => onAnswer(true)}
                    autoFocus
                >
                    {t("accept")}
                </Button>
            </DialogActions>
        </Dialog>
    );
}

export function capitalize(s: string): string {
    return s.length ? s[0].toUpperCase() + s.slice(1).toLowerCase() : s;
}
