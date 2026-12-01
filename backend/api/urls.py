from django.urls import path
from .views import PontoColetaListCreateView, PontoColetaDetailView, RegisterView

urlpatterns = [
    path('pontos/', PontoColetaListCreateView.as_view(), name='ponto_coleta_list_create'),
    path('pontos/<int:pk>/', PontoColetaDetailView.as_view(), name='ponto_coleta_detail'),
    path('register/', RegisterView.as_view(), name='register'),
]