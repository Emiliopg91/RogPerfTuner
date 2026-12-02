import { createTheme } from "@mui/material/styles";
import KeyboardArrowDownIcon from "@mui/icons-material/KeyboardArrowDown";

/// KDE Breeze Dark colors, so the window looks like the rest of the desktop (and like the former Qt UI)
export const breeze = {
    window: "#202326",
    button: "#292c30",
    view: "#141618",
    text: "#fcfcfc",
    inactiveText: "#a1a9b1",
    accent: "#3daee9",
    frame: "#3b3e42",
    control: "#4a4d52",
};

export const theme = createTheme({
    palette: {
        mode: "dark",
        primary: {
            main: breeze.accent,
            contrastText: breeze.text,
        },
        background: {
            default: breeze.window,
            paper: breeze.window,
        },
        text: {
            primary: breeze.text,
            secondary: breeze.inactiveText,
        },
        divider: breeze.frame,
        success: { main: "#27ae60" },
        error: { main: "#da4453" },
    },
    shape: {
        borderRadius: 4,
    },
    typography: {
        fontFamily: '"Noto Sans", "Segoe UI", system-ui, sans-serif',
        // Breeze default: Noto Sans 10pt (~13px)
        fontSize: 13,
        body1: { fontSize: "13px" },
        body2: { fontSize: "13px" },
        button: {
            textTransform: "none",
            fontWeight: 400,
        },
    },
    components: {
        MuiCssBaseline: {
            styleOverrides: {
                body: { userSelect: "none" },
            },
        },
        MuiButtonBase: {
            defaultProps: { disableRipple: true },
        },
        MuiPaper: {
            styleOverrides: {
                root: { backgroundImage: "none" },
            },
        },
        MuiSelect: {
            defaultProps: { size: "small", fullWidth: true, IconComponent: KeyboardArrowDownIcon },
        },
        MuiTextField: {
            defaultProps: { size: "small", fullWidth: true },
        },
        MuiOutlinedInput: {
            styleOverrides: {
                root: {
                    backgroundColor: breeze.button,
                    "& .MuiOutlinedInput-notchedOutline": { borderColor: breeze.control },
                    "&:hover:not(.Mui-disabled) .MuiOutlinedInput-notchedOutline": { borderColor: breeze.accent },
                    "&.Mui-focused .MuiOutlinedInput-notchedOutline": { borderColor: breeze.accent, borderWidth: 1 },
                    "&.Mui-disabled": { opacity: 0.6 },
                },
                input: {
                    paddingTop: 7,
                    paddingBottom: 7,
                },
            },
        },
        MuiMenu: {
            styleOverrides: {
                paper: {
                    backgroundColor: breeze.button,
                    border: `1px solid ${breeze.control}`,
                },
            },
        },
        MuiMenuItem: {
            styleOverrides: {
                root: {
                    "&.Mui-selected, &.Mui-selected:hover": { backgroundColor: breeze.accent, color: breeze.text },
                    "&:hover": { backgroundColor: "rgba(61, 174, 233, 0.25)" },
                },
            },
        },
        MuiButton: {
            defaultProps: { variant: "outlined", size: "small", disableElevation: true },
            styleOverrides: {
                root: {
                    color: breeze.text,
                    backgroundColor: breeze.button,
                    border: `1px solid ${breeze.control}`,
                    padding: "5px 14px",
                    "&.MuiButton-sizeSmall": { fontSize: "13px", padding: "5px 14px" },
                    "&:hover": { backgroundColor: breeze.button, borderColor: breeze.accent },
                    "&.Mui-disabled": { color: breeze.inactiveText, borderColor: breeze.frame, opacity: 0.6 },
                },
                // Default button of a dialog: Breeze marks it with the accent color
                contained: {
                    backgroundColor: "rgba(61, 174, 233, 0.2)",
                    borderColor: breeze.accent,
                    "&:hover": { backgroundColor: "rgba(61, 174, 233, 0.3)" },
                },
            },
        },
        MuiCheckbox: {
            defaultProps: { size: "small" },
        },
        MuiSwitch: {
            defaultProps: { size: "small" },
            styleOverrides: {
                track: { backgroundColor: breeze.control, opacity: 1 },
            },
        },
        MuiDialog: {
            styleOverrides: {
                paper: {
                    backgroundColor: breeze.window,
                    border: `1px solid ${breeze.frame}`,
                },
            },
        },
        MuiDialogTitle: {
            styleOverrides: {
                root: { fontSize: "15px", fontWeight: 500 },
            },
        },
        MuiTab: {
            styleOverrides: {
                root: { textTransform: "none", minHeight: 40 },
            },
        },
        MuiTabs: {
            styleOverrides: {
                root: { minHeight: 40 },
            },
        },
        MuiTableCell: {
            styleOverrides: {
                root: { borderColor: breeze.frame },
                head: { backgroundColor: breeze.button },
            },
        },
    },
});
