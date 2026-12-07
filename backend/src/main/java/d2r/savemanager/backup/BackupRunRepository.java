package d2r.savemanager.backup;

import java.util.Optional;

import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Modifying;
import org.springframework.data.jpa.repository.Query;
import org.springframework.transaction.annotation.Transactional;

public interface BackupRunRepository extends JpaRepository<BackupRun, Long> {

    Optional<BackupRun> findTopByOrderByIdDesc();

    /** Ne garde que l'historique récent. */
    @Modifying
    @Transactional
    @Query("delete from BackupRun r where r.id <= :maxId")
    int deleteUpTo(long maxId);
}
