package d2r.savemanager.persistence;

import java.util.List;
import java.util.Optional;

import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Modifying;
import org.springframework.data.jpa.repository.Query;

public interface ScanRunRepository extends JpaRepository<ScanRun, Long> {

    /** Dernier scan ayant écrit les données : sert à savoir si le nouveau scan apporte des changements. */
    Optional<ScanRun> findTopByChangedTrueOrderByIdDesc();

    List<ScanRun> findTop50ByOrderByIdDesc();

    /** Ne garde que l'historique récent. */
    @Modifying
    @Query("delete from ScanRun r where r.id <= :maxId and r.changed = false")
    int deleteUnchangedUpTo(long maxId);
}
