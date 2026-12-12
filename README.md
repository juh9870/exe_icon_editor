# EXE Icon Editor

A simple linux CLI for setting an icon for Windows executables

Basic usage (use --help for more details):
```bash
# Add icon into the executable
$ exe_icon_editor --executable ./file.exe --icon ./file.ico

# Output result into a different file
$ exe_icon_editor --executable ./file.exe --icon ./file.ico --output ./another_file.exe

# Short arguments
$ exe_icon_editor -e ./file.exe -i ./file.ico -o ./another_file.exe
```

Supported icon formats are .ico and .png