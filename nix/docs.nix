{pkgs, ...}: let
  inherit (pkgs) lib;

  python = pkgs.python3.withPackages (ps: [
    ps.mkdocs
    ps.mkdocs-material
  ]);

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../mkdocs.yml
      ../docs
    ];
  };
in
  pkgs.runCommand "pullix-docs" {
    nativeBuildInputs = [python];
  } ''
    cp -r ${src} source
    chmod -R u+w source
    cd source
    mkdocs build --strict --site-dir "$out"
  ''
