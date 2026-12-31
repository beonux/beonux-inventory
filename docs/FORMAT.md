<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# The two files

## inventory.json

The build of the system writes it, and it lies in the image. All text is UTF-8.

| Field | What it is |
| :--- | :--- |
| `format` | `1`. A program that reads another number stops and says so. |
| `version`, `date`, `count` | The version of Beonux, the day it was built, the number of parts. |
| `parts` | The list. |

Each part:

| Field | What it is | Must be there |
| :--- | :--- | :--- |
| `id` | Kind and name, such as `package/iwd`. It occurs once. | yes |
| `name`, `names` | The name. `names` holds `en` and `fr` where people see another one, such as Preview and Aperçu. | `name` |
| `version` | As its package says. May be empty for a picture. | yes |
| `kind` | `app`, `desktop`, `system`, `driver`, `firmware`, `font`, `picture`, `library` or `tool`. | yes |
| `what` | What it does, one sentence in `en` and `fr`. Without French, the English sentence is shown and marked as English. | `en`, or `inside` |
| `why` | Why it is there, in `en` and `fr`. Only for parts that we chose. | no |
| `words` | What somebody types who does not know the name, in `en` and `fr`. | no |
| `licence` | An SPDX expression, or the words of the project. | yes |
| `licence_known` | `false` where the licence is not a plain SPDX expression. | no |
| `source` | The address of the original project. | yes |
| `our_source` | The address of our copy of the source, once there is a release. | no |
| `package` | The address of the package. | no |
| `maker` | `beonux`, `arch` or `cachyos` for a package. For a library inside our programs, its authors. | yes |
| `direct` | `true` if we chose it, `false` if another part needs it. | yes |
| `ours` | `true` if we wrote it. | yes |
| `needed_by` | The parts that need it. | yes |
| `inside` | Our programs that contain it. | no |
| `language` | The language it is written in, where the build knows it. | no |
| `size` | Bytes on the disk. | no |
| `texts` | Its licence texts in the image, as files below `/usr/share/licenses`. None may lead out of that folder. | no |

## The list for the website

`web/parts_list.py inventory.json en` makes it. It has the parts in the order of the [rules](RULES.md), in one language, and `same`: each everyday word with the words that mean the same. `family` sorts the licences into five groups, and `from` names a place that holds at least ten projects.

Which group a licence belongs to is a help for finding, not legal advice. The licence text decides.
