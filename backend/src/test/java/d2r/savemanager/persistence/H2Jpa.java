package d2r.savemanager.persistence;

import java.lang.reflect.Proxy;
import java.util.List;
import java.util.UUID;
import java.util.function.Supplier;

import org.springframework.data.domain.PageImpl;
import org.springframework.data.domain.Pageable;
import org.springframework.data.domain.Sort;

import jakarta.persistence.EntityManager;
import jakarta.persistence.EntityManagerFactory;
import jakarta.persistence.PersistenceConfiguration;

/**
 * Hibernate sans Spring, sur une base H2 en mémoire propre à chaque instance, avec le schéma des entités du paquet
 * et la même stratégie de nommage que Spring Boot. Le test gère lui-même les transactions.
 */
final class H2Jpa implements AutoCloseable {

    final EntityManagerFactory factory;
    final EntityManager em;

    H2Jpa() {
        factory = new PersistenceConfiguration("test")
                .managedClass(ScanRun.class)
                .managedClass(SaveFileEntity.class)
                .managedClass(CharacterEntity.class)
                .managedClass(StashEntity.class)
                .managedClass(StashTabEntity.class)
                .managedClass(ItemEntity.class)
                .managedClass(ItemStatEntity.class)
                .property(PersistenceConfiguration.JDBC_URL,
                        "jdbc:h2:mem:" + UUID.randomUUID() + ";DB_CLOSE_DELAY=-1")
                .property(PersistenceConfiguration.JDBC_USER, "sa")
                .property(PersistenceConfiguration.JDBC_PASSWORD, "")
                .property("hibernate.hbm2ddl.auto", "create-drop")
                .property("hibernate.physical_naming_strategy",
                        "org.hibernate.boot.model.naming.CamelCaseToUnderscoresNamingStrategy")
                .createEntityManagerFactory();
        em = factory.createEntityManager();
    }

    /** exécute {@code work} dans une transaction (validée) et vide le contexte de persistance */
    <T> T inTransaction(Supplier<T> work) {
        em.getTransaction().begin();
        try {
            T result = work.get();
            em.getTransaction().commit();
            return result;
        } finally {
            if (em.getTransaction().isActive()) {
                em.getTransaction().rollback();
            }
            em.clear();
        }
    }

    void inTransaction(Runnable work) {
        inTransaction(() -> {
            work.run();
            return null;
        });
    }

    /** dépôt des scans factice, adossé à l'EntityManager (les requêtes que Spring Data déduirait des noms) */
    ScanRunRepository runs() {
        return (ScanRunRepository) Proxy.newProxyInstance(getClass().getClassLoader(),
                new Class<?>[] {ScanRunRepository.class}, (proxy, method, args) -> switch (method.getName()) {
                    case "findTopByChangedTrueOrderByIdDesc" -> em.createQuery(
                                    "select r from ScanRun r where r.changed = true order by r.id desc", ScanRun.class)
                            .setMaxResults(1).getResultStream().findFirst();
                    case "deleteUnchangedUpTo" -> em.createQuery(
                                    "delete from ScanRun r where r.id <= :maxId and r.changed = false")
                            .setParameter("maxId", args[0]).executeUpdate();
                    case "findAll" -> page((Pageable) args[0]);
                    default -> throw new UnsupportedOperationException(method.getName());
                });
    }

    /** page des scans, triée par identifiant dans le sens demandé (seul tri que pose {@code ScanStore.history}) */
    private PageImpl<ScanRun> page(Pageable pageable) {
        Sort.Order order = pageable.getSort().getOrderFor("id");
        String direction = order != null && order.isDescending() ? "desc" : "asc";
        List<ScanRun> content = em.createQuery("select r from ScanRun r order by r.id " + direction, ScanRun.class)
                .setFirstResult((int) pageable.getOffset()).setMaxResults(pageable.getPageSize()).getResultList();
        long total = em.createQuery("select count(r) from ScanRun r", Long.class).getSingleResult();
        return new PageImpl<>(content, pageable, total);
    }

    @Override
    public void close() {
        em.close();
        factory.close();
    }
}
