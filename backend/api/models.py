from django.db import models
from django.contrib.auth.models import User  # Usuário padrão do Django

class PontoColeta(models.Model):
    nome = models.CharField(max_length=100, help_text="Nome do ponto de coleta")
    localizacao = models.CharField(max_length=255, help_text="Endereço ou descrição do local")
    latitude = models.FloatField(help_text="Latitude para o mapa (ex: -1.4558 para Belém)")
    longitude = models.FloatField(help_text="Longitude para o mapa (ex: -48.5034 para Belém)")
    horarios = models.TextField(help_text="Horários de funcionamento, ex: 'Seg-Sex: 8h-18h'")
    descricao = models.TextField(blank=True, help_text="Descrição adicional sobre o ponto")
    created_at = models.DateTimeField(auto_now_add=True)

    def __str__(self):
        return self.nome
