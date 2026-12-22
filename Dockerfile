FROM public.ecr.aws/nginx/nginx-unprivileged:1.30-alpine
# Without this, browsers can keep showing the old page after a rebuild
RUN echo 'add_header Cache-Control no-cache;' > /etc/nginx/conf.d/no-cache.conf
COPY *.html /usr/share/nginx/html/
