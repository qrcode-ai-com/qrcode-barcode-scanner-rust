#!/usr/bin/env bash
# Upload build/svn/ to the plugin's SVN repository on WordPress.org, from a small container.
#
#   npm run build && npm run svn
#   scripts/publish-svn.sh                               shows what would change, sends nothing
#   scripts/publish-svn.sh --commit --username NAME      reads the SVN password on standard input
#
# The password is read from standard input only: it is never an argument, a variable or a file.
# The first form needs no account. One commit adds trunk/, the tag of the version and assets/.
# A version that already has a tag is refused: a published release is never rewritten.
# --repository URL uploads to another repository, for a rehearsal.
set -euo pipefail
cd "$(dirname "$0")/.."

image='alpine:3.23@sha256:469c9ea410b9215eaee7976ba6c0639039b444be8e5d638f7abbada189971eb2'
repository='https://plugins.svn.wordpress.org/qr-code-ai-qr-barcode-scanner'
username=''
commit='no'
while [ $# -gt 0 ]; do
  case "$1" in
    --commit) commit='yes'; shift ;;
    --username) username="${2:?--username needs a name}"; shift 2 ;;
    --repository) repository="${2:?--repository needs a URL}"; shift 2 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done
version="$(node -p "require('./package.json').version")"
[ -d "build/svn/tags/$version" ] || { echo "run 'npm run build && npm run svn' first" >&2; exit 2; }
if [ "$commit" = yes ]; then
  [ -n "$username" ] || { echo '--commit needs --username' >&2; exit 2; }
  if [ -t 0 ]; then echo 'Type the SVN password, then Enter:' >&2; fi
fi

# shellcheck disable=SC2016 # expanded inside the container
steps='
set -eu
apk add --no-cache --quiet subversion
svn checkout --quiet --non-interactive "$REPOSITORY" /work
cd /work
if [ -e "tags/$VERSION" ]; then echo "tags/$VERSION is already published" >&2; exit 1; fi
mkdir -p trunk tags assets
for part in trunk assets; do
  find "$part" -type f ! -path "*/.svn/*" | while read -r file; do
    [ -e "/svn/$file" ] || svn delete --quiet "$file"
  done
  cp -R "/svn/$part/." "$part/"
  svn add --quiet --force --parents "$part"
done
svn add --quiet --force --depth empty tags
# Without its type, the directory offers a picture as a download instead of showing it.
svn propset --quiet svn:mime-type image/png assets/*.png
svn copy --quiet trunk "tags/$VERSION"
diff -r "/svn/tags/$VERSION" "tags/$VERSION"
svn status
if [ "$COMMIT" = yes ]; then
  IFS= read -r password
  printf %s "$password" | svn commit --non-interactive --no-auth-cache --username "$SVN_USER" \
    --password-from-stdin --message "Release $VERSION"
else
  echo "Nothing was sent. Add --commit --username NAME to upload version $VERSION."
fi
'
exec docker run --rm --interactive \
  --volume "$PWD/build/svn:/svn:ro" \
  --env REPOSITORY="$repository" --env VERSION="$version" --env COMMIT="$commit" --env SVN_USER="$username" \
  "$image" sh -c "$steps"
