set -e 
if [ "$1" == "--help" ]; then
    echo -e "./build.sh\n It builds binary without warnings";
    exit 0;
fi
RUSTFLAGS="-Awarnings" cargo build
