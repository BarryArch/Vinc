@rem Starts vinc from cmd or PowerShell. --launcher lets vinc.exe start its window in the background,
@rem so the command returns instead of waiting for vinc to exit.
@"%~dp0..\vinc.exe" --launcher %*
