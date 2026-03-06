set -e
if [ "$1" == "--help" ]; then
    echo -e "./run.sh filename\n It build and opens the file in nvim";
    exit 0;
fi
./build.sh
PATH=$PATH:$(pwd) nvim $1
