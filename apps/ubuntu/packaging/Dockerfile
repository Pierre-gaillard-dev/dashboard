# Image du dépôt apt : nginx qui sert les fichiers déjà signés.
# Le contexte de build est le dossier produit par build-repo.sh :
#   docker build -f packaging/Dockerfile -t overkill-apt <dossier du dépôt>
FROM nginx:stable-alpine

COPY . /usr/share/nginx/html/

EXPOSE 80
