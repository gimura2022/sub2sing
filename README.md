# sub2sing
sub2sing is a utitly for convertation subscriptions to sing-box configuration

## installation
### Nixos
you can install `sub2sing` systemwide in nixos using nix flakes:
```nix
{
  description = "system flake";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    sub2sing = {
      url = "github:gimura2022/sub2sing";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, sub2sing, ... }: {
    nixosConfigurations.my-cool-system = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ./configuration.nix

        {
          environment.systemPackages = [ sub2sing.packages.default ];
        }
      ];
    };
  };
}
```
or use `nix` command: `nix run github:gimura2022/sub2sing`

## usage
`sub2sing [OPTIONS] <SUB> <TEMPLATE>`

arguments:
| name | description | argument format | file format |
|------|-------------|-----------------|-------------|
| `<SUB>` | subcription | path or url | vpn links separated by new lines |
| `<TEMPLATE>` | template | path or url | json with object in root |

options:
| name | description |
|------|-------------|
| `-s, --sub-from-arg` | read subscriprion from argument |
| `-t, --template-from-arg` | read template from argument |

utility reads subscription links, parses it and writes it using sing-box format into json to stdout using template for all fields exclude `outbounds`

## examples
### generating config using url and empty template
```
$ sub2sing -t https://... {}
{"outbounds":[...]}
```
