#!/bin/sh
set -eu

sudo apt-get remove -y 'php.*' || true
sudo apt-get remove -y azure-cli microsoft-edge-stable google-chrome-stable firefox powershell mono-devel || true
sudo apt-get autoremove -y
sudo apt-get clean

rm -rf /usr/share/dotnet/
