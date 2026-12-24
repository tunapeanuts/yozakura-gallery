#!/usr/bin/env bash
# Writes how many hearts the discussion of each theme and ui has to a file,
# for `yozakura-gallery --site DIR --likes FILE`: a line for each, with its
# file, the hearts and the discussion's address, a tab between them. With
# --create it first opens a discussion for each that has none yet.
#
#   GITHUB_REPOSITORY=OWNER/NAME .github/likes.sh [--create] FILE
#
# It needs gh, signed in or with GH_TOKEN set. The discussions are in the
# category Announcements, where only the repository's maintainers can open
# one, each titled with its file's path without `.rs`.
set -euo pipefail

create=
if [ "${1-}" = --create ]; then
  create=yes
  shift
fi
file=${1:?say which file to write}
repository=${GITHUB_REPOSITORY:?set it to OWNER/NAME}
owner=${repository%/*}
name=${repository#*/}
page=https://$owner.github.io/$name

ids=$(gh api graphql -f owner="$owner" -f name="$name" -f query='
  query($owner: String!, $name: String!) {
    repository(owner: $owner, name: $name) {
      id
      discussionCategories(first: 50) { nodes { id slug } }
    }
  }' --jq '.data.repository
    | [.id, (.discussionCategories.nodes[] | select(.slug == "announcements") | .id)]
    | @tsv')
read -r repository_id category <<<"$ids"
: "${category:?there is no category Announcements; turn the discussions on}"

# Each discussion there: its title, its hearts and its address.
found=$(gh api graphql --paginate -f owner="$owner" -f name="$name" -f category="$category" -f query='
  query($owner: String!, $name: String!, $category: ID!, $endCursor: String) {
    repository(owner: $owner, name: $name) {
      discussions(first: 100, after: $endCursor, categoryId: $category) {
        nodes { title url reactions(content: HEART) { totalCount } }
        pageInfo { hasNextPage endCursor }
      }
    }
  }' --jq '.data.repository.discussions.nodes[]
    | [.title, .reactions.totalCount, .url] | @tsv')

likes=
for path in themes/*.rs ui/*.rs; do
  title=${path%.rs}
  line=$(awk -F '\t' -v title="$title" '$1 == title { print $2 "\t" $3; exit }' <<<"$found")
  if [ -z "$line" ] && [ -n "$create" ]; then
    body="![$title]($page/$title.png)

[\`$path\`](https://github.com/$repository/blob/main/$path), on [the gallery's page]($page/?q=${title#*/}).

Do you like it? React to this post with ❤️. The hearts here are its likes on the page, where the most liked can be put first. Comments are welcome too."
    url=$(gh api graphql -f repository="$repository_id" -f category="$category" \
      -f title="$title" -f body="$body" -f query='
      mutation($repository: ID!, $category: ID!, $title: String!, $body: String!) {
        createDiscussion(input: {repositoryId: $repository, categoryId: $category, title: $title, body: $body}) {
          discussion { url }
        }
      }' --jq .data.createDiscussion.discussion.url)
    echo "opened $url for $path" >&2
    line="0"$'\t'"$url"
    # GitHub turns away many posts at once.
    sleep 2
  fi
  if [ -n "$line" ]; then
    likes+="$path"$'\t'"$line"$'\n'
  fi
done
printf '%s' "$likes" >"$file"
