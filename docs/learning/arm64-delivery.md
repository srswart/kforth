# Which version of the command ran?

A knotforth source file, an installed compiler and a generated command can all have different lifetimes. Predict the stack after `b!`, `b@` and `nip` in the program below. If you edit the byte and a rebuild fails, what will running the old command tell you?

On Apple Silicon with the Apple Command Line Tools, start in the extracted ARM kit. Use a disposable directory so you can remove the compiler and still run the program.

```sh
kit=$PWD
work=$(mktemp -d)
cd "$work"
python3 "$kit/install.py" --prefix "$work/tools" --verify-arm64
cli="$work/tools/bin/kforth"
printf '%s\n' ': main ( -- i32 ) 1 buffer &mut 0 42 b! & 0 b@ nip ;' > byte.kf
exe=$("$cli" build byte.kf --target arm64-macos-direct) && "$exe"
cp "$exe" saved
printf '%s\n' ': main ( -- i32 ) 1 buffer &mut 0 7 b! & 0 b@ nip ;' > byte.kf
if DEVELOPER_DIR="$work/missing" "$cli" build byte.kf --target arm64-macos-direct >path.txt 2>error.txt
then exit 1
fi
test ! -s path.txt && test -s error.txt && cmp saved "$exe" && "$exe"
exe=$("$cli" build byte.kf --target arm64-macos-direct) && "$exe"
python3 "$kit/install.py" --prefix "$work/tools" --uninstall
env -i PATH='' ./saved
```

1. Which build checked both the old and new literal types? At which step could you first observe the new byte?
2. What do the status, empty path file and byte comparison each establish after the failed rebuild?
3. Inspect `otool -l saved` and `otool -L saved`. Which observation would you still need before claiming the command runs on macOS 13?
4. For a service repeatedly scoring games, where would you start the clock to measure scoring throughput? What changes if each game launches its own process?

[Worked trace and evidence](arm64-delivery-answers.md)
